use axum::{
    Json,
    extract::{Path, State},
};
use sa_token_plugin_axum::LoginIdExtractor;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, EntityTrait, QueryFilter, QueryOrder, Set,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::AppState;
use crate::entities::{metric, workspace_project, workspace_todo, workspace_trend};
use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDto {
    pub title: String,
    pub content: String,
    pub group: String,
    pub date: String,
    pub color: String,
    pub icon: String,
    pub url: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodoDto {
    pub id: i64,
    pub completed: bool,
    pub content: String,
    pub date: String,
    pub title: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrendDto {
    pub avatar: String,
    pub content: String,
    pub date: String,
    pub title: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceDto {
    pub stats: Value,
    pub projects: Vec<ProjectDto>,
    pub quick_nav: Value,
    pub todos: Vec<TodoDto>,
    pub trends: Vec<TrendDto>,
    pub visits_source: Value,
}

#[derive(Debug, Deserialize)]
pub struct TodoToggleRequest {
    pub completed: bool,
}

pub async fn analytics(State(state): State<AppState>) -> AppResult<Value> {
    let value = load_metric(&state, "analytics").await?;
    Ok(Json(crate::error::ApiResponse::ok(value)))
}

pub async fn workspace(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
) -> AppResult<WorkspaceDto> {
    let dataset = load_metric(&state, "workspace").await?;

    let projects = workspace_project::Entity::find()
        .order_by_asc(workspace_project::Column::Sort)
        .all(&state.db)
        .await?;
    let todos = workspace_todo::Entity::find()
        .filter(
            Condition::any()
                .add(workspace_todo::Column::UserId.is_null())
                .add(workspace_todo::Column::UserId.eq(login_id)),
        )
        .order_by_asc(workspace_todo::Column::Sort)
        .all(&state.db)
        .await?;
    let trends = workspace_trend::Entity::find()
        .order_by_asc(workspace_trend::Column::Sort)
        .all(&state.db)
        .await?;

    Ok(Json(crate::error::ApiResponse::ok(WorkspaceDto {
        stats: dataset
            .get("stats")
            .cloned()
            .unwrap_or_else(|| serde_json::json!({})),
        quick_nav: dataset
            .get("quickNav")
            .cloned()
            .unwrap_or_else(|| serde_json::json!([])),
        visits_source: dataset
            .get("visitsSource")
            .cloned()
            .unwrap_or_else(|| serde_json::json!([])),
        projects: projects
            .into_iter()
            .map(|project| ProjectDto {
                title: project.title,
                content: project.content,
                group: project.group_name,
                date: project.date,
                color: project.color,
                icon: project.icon,
                url: project.url,
            })
            .collect(),
        todos: todos
            .into_iter()
            .map(|todo| TodoDto {
                id: todo.id,
                completed: todo.completed,
                content: todo.content,
                date: todo.date,
                title: todo.title,
            })
            .collect(),
        trends: trends
            .into_iter()
            .map(|trend| TrendDto {
                avatar: trend.avatar,
                content: trend.content,
                date: trend.date,
                title: trend.title,
            })
            .collect(),
    })))
}

pub async fn toggle_todo(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
    Path(id): Path<i64>,
    Json(payload): Json<TodoToggleRequest>,
) -> AppResult<()> {
    let existing = workspace_todo::Entity::find_by_id(id)
        .filter(
            Condition::any()
                .add(workspace_todo::Column::UserId.is_null())
                .add(workspace_todo::Column::UserId.eq(login_id)),
        )
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Todo not found".into()))?;
    workspace_todo::ActiveModel {
        id: Set(existing.id),
        completed: Set(payload.completed),
        ..Default::default()
    }
    .update(&state.db)
    .await?;
    Ok(Json(crate::error::ApiResponse::ok(())))
}

async fn load_metric(state: &AppState, key: &str) -> Result<Value, AppError> {
    let record = metric::Entity::find_by_id(key.to_owned())
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Metric `{key}` is not configured")))?;
    Ok(record.value)
}
