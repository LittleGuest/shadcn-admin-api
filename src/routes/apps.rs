use axum::{
    Json,
    extract::{Path, State},
};
use sea_orm::{ActiveModelTrait, EntityTrait, QueryOrder, Set};
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::entities::app;
use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppDto {
    pub id: i64,
    pub name: String,
    pub logo: String,
    pub description_key: String,
    pub connected: bool,
}

#[derive(Debug, Deserialize)]
pub struct ConnectionRequest {
    pub connected: bool,
}

pub async fn list(State(state): State<AppState>) -> AppResult<Vec<AppDto>> {
    let apps = app::Entity::find()
        .order_by_asc(app::Column::Sort)
        .all(&state.db)
        .await?;
    Ok(Json(crate::error::ApiResponse::ok(
        apps.into_iter().map(to_dto).collect(),
    )))
}

pub async fn set_connection(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(payload): Json<ConnectionRequest>,
) -> AppResult<AppDto> {
    let existing = app::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("App not found".into()))?;
    app::ActiveModel {
        id: Set(existing.id),
        connected: Set(payload.connected),
        ..Default::default()
    }
    .update(&state.db)
    .await?;
    let updated = app::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("App not found".into()))?;
    Ok(Json(crate::error::ApiResponse::ok(to_dto(updated))))
}

fn to_dto(model: app::Model) -> AppDto {
    AppDto {
        id: model.id,
        name: model.name,
        logo: model.logo,
        description_key: model.description_key,
        connected: model.connected,
    }
}
