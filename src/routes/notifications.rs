use axum::{
    Json,
    extract::{Path, State},
};
use chrono::{DateTime, Utc};
use sa_token_plugin_axum::LoginIdExtractor;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, EntityTrait, QueryFilter, QueryOrder, Set,
};
use serde::Serialize;

use crate::AppState;
use crate::entities::notification;
use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationDto {
    pub id: i64,
    pub title: String,
    pub message: String,
    pub avatar: String,
    pub is_read: bool,
    pub link: Option<String>,
    pub created_at: DateTime<Utc>,
}

pub async fn list(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
) -> AppResult<Vec<NotificationDto>> {
    let rows = notification::Entity::find()
        .filter(visible_to(&login_id))
        .order_by_desc(notification::Column::CreatedAt)
        .all(&state.db)
        .await?;
    Ok(Json(crate::error::ApiResponse::ok(
        rows.into_iter().map(to_dto).collect(),
    )))
}

pub async fn mark_read(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
    Path(id): Path<i64>,
) -> AppResult<()> {
    let existing = notification::Entity::find_by_id(id)
        .filter(visible_to(&login_id))
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Notification not found".into()))?;
    notification::ActiveModel {
        id: Set(existing.id),
        is_read: Set(true),
        ..Default::default()
    }
    .update(&state.db)
    .await?;
    Ok(Json(crate::error::ApiResponse::ok(())))
}

pub async fn mark_all_read(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
) -> AppResult<()> {
    notification::Entity::update_many()
        .set(notification::ActiveModel {
            is_read: Set(true),
            ..Default::default()
        })
        .filter(visible_to(&login_id))
        .exec(&state.db)
        .await?;
    Ok(Json(crate::error::ApiResponse::ok(())))
}

pub async fn remove(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
    Path(id): Path<i64>,
) -> AppResult<()> {
    notification::Entity::delete_many()
        .filter(notification::Column::Id.eq(id))
        .filter(visible_to(&login_id))
        .exec(&state.db)
        .await?;
    Ok(Json(crate::error::ApiResponse::ok(())))
}

pub async fn clear(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
) -> AppResult<()> {
    notification::Entity::delete_many()
        .filter(visible_to(&login_id))
        .exec(&state.db)
        .await?;
    Ok(Json(crate::error::ApiResponse::ok(())))
}

fn visible_to(login_id: &str) -> Condition {
    Condition::any()
        .add(notification::Column::UserId.is_null())
        .add(notification::Column::UserId.eq(login_id))
}

fn to_dto(model: notification::Model) -> NotificationDto {
    NotificationDto {
        id: model.id,
        title: model.title,
        message: model.message,
        avatar: model.avatar,
        is_read: model.is_read,
        link: model.link,
        created_at: model.created_at,
    }
}
