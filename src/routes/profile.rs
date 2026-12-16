use axum::{Json, extract::State};
use sa_token_plugin_axum::LoginIdExtractor;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::AppState;
use crate::auth::load_account;
use crate::entities::{user, user_setting};
use crate::error::{AppError, AppResult};
use crate::password::{hash_password, verify_password};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileDto {
    pub id: String,
    pub account_no: String,
    pub username: String,
    pub email: String,
    pub phone_number: String,
    pub real_name: String,
    pub avatar: Option<String>,
    pub introduction: Option<String>,
    pub business_role: String,
    pub roles: Vec<String>,
    pub notification_settings: Value,
    pub security_settings: Value,
    pub app_settings: Value,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProfileRequest {
    #[serde(default)]
    pub real_name: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub introduction: Option<String>,
    #[serde(default)]
    pub avatar: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSettingsRequest {
    #[serde(default)]
    pub notification_settings: Option<Value>,
    #[serde(default)]
    pub security_settings: Option<Value>,
    #[serde(default)]
    pub app_settings: Option<Value>,
}

pub async fn get_profile(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
) -> AppResult<ProfileDto> {
    let (account, roles) = load_account(&state.db, &login_id).await?;
    let settings = load_settings(&state, &login_id).await?;
    Ok(Json(crate::error::ApiResponse::ok(ProfileDto {
        id: account.id,
        account_no: account.account_no,
        username: account.username,
        email: account.email,
        phone_number: account.phone_number,
        real_name: account.real_name,
        avatar: account.avatar,
        introduction: account.introduction,
        business_role: account.role,
        roles,
        notification_settings: settings.notification_settings,
        security_settings: settings.security_settings,
        app_settings: settings.app_settings,
    })))
}

pub async fn update_profile(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
    Json(payload): Json<UpdateProfileRequest>,
) -> AppResult<ProfileDto> {
    let (existing, _) = load_account(&state.db, &login_id).await?;

    if let Some(username) = payload.username.as_ref() {
        let conflict = user::Entity::find()
            .filter(user::Column::Username.eq(username.clone()))
            .filter(user::Column::Id.ne(&login_id))
            .one(&state.db)
            .await?;
        if conflict.is_some() {
            return Err(AppError::Conflict("This username is already taken".into()));
        }
    }

    user::ActiveModel {
        id: Set(existing.id),
        real_name: payload
            .real_name
            .map(Set)
            .unwrap_or_else(|| Set(existing.real_name)),
        username: payload
            .username
            .map(Set)
            .unwrap_or_else(|| Set(existing.username)),
        introduction: payload
            .introduction
            .map(|value| Set(Some(value)))
            .unwrap_or_else(|| Set(existing.introduction)),
        avatar: payload
            .avatar
            .map(|value| Set(Some(value)))
            .unwrap_or_else(|| Set(existing.avatar)),
        updated_at: Set(chrono::Utc::now()),
        ..Default::default()
    }
    .update(&state.db)
    .await?;

    get_profile(State(state), LoginIdExtractor(login_id)).await
}

pub async fn change_password(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
    Json(payload): Json<ChangePasswordRequest>,
) -> AppResult<()> {
    if payload.new_password.len() < 7 {
        return Err(AppError::BadRequest(
            "The new password must be at least 7 characters long".into(),
        ));
    }
    let (existing, _) = load_account(&state.db, &login_id).await?;
    if !verify_password(&payload.current_password, &existing.password_hash) {
        return Err(AppError::BadRequest("The current password is incorrect".into()));
    }
    user::ActiveModel {
        id: Set(existing.id),
        password_hash: Set(hash_password(&payload.new_password)?),
        updated_at: Set(chrono::Utc::now()),
        ..Default::default()
    }
    .update(&state.db)
    .await?;
    Ok(Json(crate::error::ApiResponse::ok(())))
}

pub async fn update_settings(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
    Json(payload): Json<UpdateSettingsRequest>,
) -> AppResult<ProfileDto> {
    let existing = load_settings(&state, &login_id).await?;
    let notification = merge(existing.notification_settings, payload.notification_settings);
    let security = merge(existing.security_settings, payload.security_settings);
    let app = merge(existing.app_settings, payload.app_settings);
    user_setting::ActiveModel {
        user_id: Set(login_id.clone()),
        notification_settings: Set(notification),
        security_settings: Set(security),
        app_settings: Set(app),
        updated_at: Set(chrono::Utc::now()),
    }
    .update(&state.db)
    .await?;

    get_profile(State(state), LoginIdExtractor(login_id)).await
}

async fn load_settings(
    state: &AppState,
    login_id: &str,
) -> Result<user_setting::Model, AppError> {
    if let Some(settings) = user_setting::Entity::find_by_id(login_id.to_owned())
        .one(&state.db)
        .await?
    {
        return Ok(settings);
    }
    let model = user_setting::ActiveModel {
        user_id: Set(login_id.to_owned()),
        notification_settings: Set(serde_json::json!({
            "accountPassword": true,
            "systemMessage": true,
            "todoTask": true
        })),
        security_settings: Set(serde_json::json!({
            "accountPassword": true,
            "securityPhone": true,
            "securityQuestion": true,
            "securityEmail": true,
            "securityMfa": false
        })),
        app_settings: Set(serde_json::json!({})),
        updated_at: Set(chrono::Utc::now()),
    }
    .insert(&state.db)
    .await?;
    Ok(model)
}

fn merge(mut base: Value, patch: Option<Value>) -> Value {
    if let (Some(target), Some(Value::Object(source))) = (base.as_object_mut(), patch) {
        for (key, value) in source {
            target.insert(key, value);
        }
    }
    base
}
