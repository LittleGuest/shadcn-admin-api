use axum::{
    Json,
    extract::{Path, State},
};
use chrono::{DateTime, Duration, Utc};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, Set,
};
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::entities::task;
use crate::error::{AppError, AppResult};
use crate::routes::users::BulkIds;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskDto {
    pub id: String,
    pub title: String,
    pub status: String,
    pub label: String,
    pub priority: String,
    pub description: String,
    pub assignee: String,
    pub due_date: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskPayload {
    pub title: String,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub priority: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub assignee: Option<String>,
    #[serde(default)]
    pub due_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct ImportRequest {
    pub content: String,
}

pub async fn list(State(state): State<AppState>) -> AppResult<Vec<TaskDto>> {
    let tasks = task::Entity::find()
        .order_by_desc(task::Column::CreatedAt)
        .all(&state.db)
        .await?;
    Ok(Json(crate::error::ApiResponse::ok(
        tasks.into_iter().map(to_dto).collect(),
    )))
}

pub async fn create(
    State(state): State<AppState>,
    Json(payload): Json<TaskPayload>,
) -> AppResult<TaskDto> {
    if payload.title.trim().is_empty() {
        return Err(AppError::BadRequest("A task title is required".into()));
    }
    let now = Utc::now();
    let total = task::Entity::find().count(&state.db).await.unwrap_or(0);
    let model = task::ActiveModel {
        id: Set(format!("TASK-{}", 1000 + total)),
        title: Set(payload.title.trim().to_owned()),
        status: Set(payload.status.unwrap_or_else(|| "todo".into())),
        label: Set(payload.label.unwrap_or_else(|| "feature".into())),
        priority: Set(payload.priority.unwrap_or_else(|| "medium".into())),
        description: Set(payload.description.unwrap_or_default()),
        assignee: Set(payload.assignee.unwrap_or_default()),
        due_date: Set(payload.due_date.or_else(|| Some(now + Duration::days(14)))),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&state.db)
    .await?;
    Ok(Json(crate::error::ApiResponse::ok(to_dto(model))))
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<TaskPayload>,
) -> AppResult<TaskDto> {
    let existing = task::Entity::find_by_id(id.clone())
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Task not found".into()))?;
    let task_id = existing.id.clone();

    task::ActiveModel {
        id: Set(task_id),
        title: Set(payload.title),
        status: payload
            .status
            .map(Set)
            .unwrap_or_else(|| Set(existing.status)),
        label: payload
            .label
            .map(Set)
            .unwrap_or_else(|| Set(existing.label)),
        priority: payload
            .priority
            .map(Set)
            .unwrap_or_else(|| Set(existing.priority)),
        description: payload
            .description
            .map(Set)
            .unwrap_or_else(|| Set(existing.description)),
        assignee: payload
            .assignee
            .map(Set)
            .unwrap_or_else(|| Set(existing.assignee)),
        due_date: Set(payload.due_date.or(existing.due_date)),
        updated_at: Set(Utc::now()),
        ..Default::default()
    }
    .update(&state.db)
    .await?;

    let updated = task::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Task not found".into()))?;
    Ok(Json(crate::error::ApiResponse::ok(to_dto(updated))))
}

pub async fn remove(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<()> {
    task::Entity::delete_by_id(id)
        .exec(&state.db)
        .await?;
    Ok(Json(crate::error::ApiResponse::ok(())))
}

pub async fn remove_many(
    State(state): State<AppState>,
    Json(payload): Json<BulkIds>,
) -> AppResult<()> {
    task::Entity::delete_many()
        .filter(task::Column::Id.is_in(payload.ids))
        .exec(&state.db)
        .await?;
    Ok(Json(crate::error::ApiResponse::ok(())))
}

pub async fn import(
    State(state): State<AppState>,
    Json(payload): Json<ImportRequest>,
) -> AppResult<Vec<TaskDto>> {
    let now = Utc::now();
    let mut created = Vec::new();
    let mut count = task::Entity::find().count(&state.db).await.unwrap_or(0);

    for (index, line) in payload.content.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if index == 0 && line.to_lowercase().starts_with("title,") {
            continue;
        }
        let mut parts = line.split(',').map(str::trim);
        let title = parts.next().unwrap_or_default();
        if title.is_empty() {
            continue;
        }
        count += 1;
        let model = task::ActiveModel {
            id: Set(format!("TASK-{}", 1000 + count)),
            title: Set(title.to_owned()),
            status: Set(parts.next().unwrap_or("todo").to_owned()),
            label: Set(parts.next().unwrap_or("feature").to_owned()),
            priority: Set(parts.next().unwrap_or("medium").to_owned()),
            description: Set(String::new()),
            assignee: Set(String::new()),
            due_date: Set(Some(now + Duration::days(14))),
            created_at: Set(now),
            updated_at: Set(now),
        }
        .insert(&state.db)
        .await?;
        created.push(to_dto(model));
    }
    Ok(Json(crate::error::ApiResponse::ok(created)))
}

fn to_dto(model: task::Model) -> TaskDto {
    TaskDto {
        id: model.id,
        title: model.title,
        status: model.status,
        label: model.label,
        priority: model.priority,
        description: model.description,
        assignee: model.assignee,
        due_date: model.due_date,
        created_at: model.created_at,
        updated_at: model.updated_at,
    }
}
