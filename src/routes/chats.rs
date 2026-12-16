use axum::{
    Json,
    extract::{Path, State},
};
use chrono::{DateTime, Utc};
use sea_orm::{ActiveModelTrait, EntityTrait, QueryOrder, Set};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::AppState;
use crate::entities::{chat, message};
use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MessageDto {
    pub id: i64,
    pub sender: String,
    pub message: String,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConversationDto {
    pub id: String,
    pub profile: String,
    pub username: String,
    pub full_name: String,
    pub title: String,
    pub messages: Vec<MessageDto>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewConversationRequest {
    pub full_name: String,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub profile: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SendMessageRequest {
    #[serde(default)]
    pub sender: Option<String>,
    pub message: String,
}

pub async fn conversations(State(state): State<AppState>) -> AppResult<Vec<ConversationDto>> {
    let rows = chat::Entity::find()
        .order_by_asc(chat::Column::Sort)
        .all(&state.db)
        .await?;
    let mut result = Vec::new();
    for row in rows {
        let messages = message::Entity::find()
            .filter(message::Column::ConversationId.eq(&row.id))
            .order_by_desc(message::Column::SentAt)
            .all(&state.db)
            .await?;
        result.push(ConversationDto {
            id: row.id,
            profile: row.profile,
            username: row.username,
            full_name: row.full_name,
            title: row.title,
            messages: messages.into_iter().map(to_message_dto).collect(),
        });
    }
    Ok(Json(crate::error::ApiResponse::ok(result)))
}

pub async fn create_conversation(
    State(state): State<AppState>,
    Json(payload): Json<NewConversationRequest>,
) -> AppResult<ConversationDto> {
    let full_name = payload.full_name.trim();
    if full_name.is_empty() {
        return Err(AppError::BadRequest("A contact name is required".into()));
    }
    let id = Uuid::new_v4().to_string();
    let model = chat::ActiveModel {
        id: Set(id.clone()),
        profile: Set(payload
            .profile
            .unwrap_or_else(|| "/avatars/01.png".into())),
        username: Set(payload
            .username
            .unwrap_or_else(|| full_name.to_lowercase().replace(' ', "_"))),
        full_name: Set(full_name.to_owned()),
        title: Set(payload.title.unwrap_or_default()),
        sort: Set(Utc::now().timestamp_millis()),
    }
    .insert(&state.db)
    .await?;
    Ok(Json(crate::error::ApiResponse::ok(ConversationDto {
        id: model.id,
        profile: model.profile,
        username: model.username,
        full_name: model.full_name,
        title: model.title,
        messages: Vec::new(),
    })))
}

pub async fn send_message(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<SendMessageRequest>,
) -> AppResult<MessageDto> {
    if payload.message.trim().is_empty() {
        return Err(AppError::BadRequest("A message is required".into()));
    }
    chat::Entity::find_by_id(id.clone())
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("Conversation not found".into()))?;

    let model = message::ActiveModel {
        id: sea_orm::ActiveValue::NotSet,
        conversation_id: Set(id),
        sender: Set(payload.sender.unwrap_or_else(|| "You".into())),
        message: Set(payload.message.trim().to_owned()),
        sent_at: Set(Utc::now()),
    }
    .insert(&state.db)
    .await?;
    Ok(Json(crate::error::ApiResponse::ok(to_message_dto(model))))
}

fn to_message_dto(model: message::Model) -> MessageDto {
    MessageDto {
        id: model.id,
        sender: model.sender,
        message: model.message,
        timestamp: model.sent_at,
    }
}

use sea_orm::ColumnTrait;
use sea_orm::QueryFilter;
