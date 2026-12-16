use axum::{
    Json,
    extract::{Path, State},
};
use chrono::Utc;
use sa_token_plugin_axum::LoginIdExtractor;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, Set,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::AppState;
use crate::auth::load_account;
use crate::entities::{user, user_role, user_setting};
use crate::error::{AppError, AppResult};
use crate::password::hash_password;
use crate::routes::auth::ensure_staff;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserDto {
    pub id: String,
    pub first_name: String,
    pub last_name: String,
    pub username: String,
    pub email: String,
    pub phone_number: String,
    pub status: String,
    pub role: String,
    pub created_at: chrono::DateTime<Utc>,
    pub updated_at: chrono::DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateUserRequest {
    pub first_name: String,
    pub last_name: String,
    pub username: String,
    pub email: String,
    pub phone_number: String,
    pub role: String,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserRequest {
    #[serde(default)]
    pub first_name: Option<String>,
    #[serde(default)]
    pub last_name: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone_number: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct InviteUserRequest {
    pub email: String,
    pub role: String,
    #[serde(default)]
    pub desc: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BulkIds {
    pub ids: Vec<String>,
}

pub async fn list(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
) -> AppResult<Vec<UserDto>> {
    let (_, roles) = load_account(&state.db, &login_id).await?;
    ensure_staff(&roles)?;

    let users = user::Entity::find()
        .order_by_desc(user::Column::CreatedAt)
        .all(&state.db)
        .await?;
    Ok(Json(crate::error::ApiResponse::ok(
        users.into_iter().map(to_dto).collect(),
    )))
}

pub async fn create(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
    Json(payload): Json<CreateUserRequest>,
) -> AppResult<UserDto> {
    let (_, roles) = load_account(&state.db, &login_id).await?;
    ensure_staff(&roles)?;

    let email = payload.email.trim().to_lowercase();
    if user::Entity::find()
        .filter(user::Column::Email.eq(&email))
        .one(&state.db)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict("This email is already registered".into()));
    }

    let now = Utc::now();
    let password = payload.password.filter(|value| !value.is_empty());
    let total = user::Entity::find().count(&state.db).await.unwrap_or(0) + 1;
    let real_name = format!("{} {}", payload.first_name, payload.last_name);
    let account = user::ActiveModel {
        id: Set(Uuid::new_v4().to_string()),
        account_no: Set(format!("ACC{total:04}")),
        username: Set(payload.username),
        first_name: Set(payload.first_name),
        last_name: Set(payload.last_name),
        email: Set(email),
        phone_number: Set(payload.phone_number),
        avatar: Set(None),
        password_hash: Set(hash_password(password.as_deref().unwrap_or("12345678"))?),
        status: Set(payload.status.unwrap_or_else(|| "active".into())),
        role: Set(payload.role.clone()),
        real_name: Set(real_name),
        introduction: Set(None),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&state.db)
    .await?;

    replace_access_role(&state, &account.id, &payload.role).await?;
    ensure_settings(&state, &account.id).await?;
    Ok(Json(crate::error::ApiResponse::ok(to_dto(account))))
}

pub async fn invite(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
    Json(payload): Json<InviteUserRequest>,
) -> AppResult<UserDto> {
    let (_, roles) = load_account(&state.db, &login_id).await?;
    ensure_staff(&roles)?;

    let email = payload.email.trim().to_lowercase();
    if !email.contains('@') {
        return Err(AppError::BadRequest("A valid email address is required".into()));
    }
    if user::Entity::find()
        .filter(user::Column::Email.eq(&email))
        .one(&state.db)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict("This email is already registered".into()));
    }

    let now = Utc::now();
    let local = email
        .split('@')
        .next()
        .unwrap_or("invited")
        .to_owned();
    let total = user::Entity::find().count(&state.db).await.unwrap_or(0) + 1;
    let account = user::ActiveModel {
        id: Set(Uuid::new_v4().to_string()),
        account_no: Set(format!("ACC{total:04}")),
        username: Set(format!("{local}.{}", total)),
        first_name: Set(local.to_owned()),
        last_name: Set(String::new()),
        email: Set(email),
        phone_number: Set(String::new()),
        avatar: Set(None),
        password_hash: Set(hash_password("12345678")?),
        status: Set("invited".into()),
        role: Set(payload.role.clone()),
        real_name: Set(local.to_owned()),
        introduction: Set(payload.desc),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&state.db)
    .await?;

    replace_access_role(&state, &account.id, &payload.role).await?;
    ensure_settings(&state, &account.id).await?;
    Ok(Json(crate::error::ApiResponse::ok(to_dto(account))))
}

pub async fn update(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
    Path(id): Path<String>,
    Json(payload): Json<UpdateUserRequest>,
) -> AppResult<UserDto> {
    let (_, roles) = load_account(&state.db, &login_id).await?;
    ensure_staff(&roles)?;

    let existing = user::Entity::find_by_id(id.clone())
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".into()))?;

    let role = payload.role.clone().unwrap_or_else(|| existing.role.clone());
    let real_name = match (&payload.first_name, &payload.last_name) {
        (Some(first), Some(last)) => format!("{first} {last}"),
        (Some(first), None) => format!("{first} {}", existing.last_name),
        (None, Some(last)) => format!("{} {last}", existing.first_name),
        (None, None) => existing.real_name.clone(),
    };

    let password_hash = match payload.password.filter(|value| !value.is_empty()) {
        Some(password) => Some(hash_password(&password)?),
        None => None,
    };

    user::ActiveModel {
        id: Set(existing.id.clone()),
        first_name: payload
            .first_name
            .map(Set)
            .unwrap_or_else(|| Set(existing.first_name.clone())),
        last_name: payload
            .last_name
            .map(Set)
            .unwrap_or_else(|| Set(existing.last_name.clone())),
        username: payload
            .username
            .map(Set)
            .unwrap_or_else(|| Set(existing.username.clone())),
        email: payload
            .email
            .map(|email| Set(email.trim().to_lowercase()))
            .unwrap_or_else(|| Set(existing.email.clone())),
        phone_number: payload
            .phone_number
            .map(Set)
            .unwrap_or_else(|| Set(existing.phone_number.clone())),
        status: payload
            .status
            .map(Set)
            .unwrap_or_else(|| Set(existing.status.clone())),
        role: Set(role.clone()),
        real_name: Set(real_name),
        password_hash: password_hash
            .map(Set)
            .unwrap_or_else(|| Set(existing.password_hash.clone())),
        updated_at: Set(Utc::now()),
        ..Default::default()
    }
    .update(&state.db)
    .await?;

    replace_access_role(&state, &id, &role).await?;

    let updated = user::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".into()))?;
    Ok(Json(crate::error::ApiResponse::ok(to_dto(updated))))
}

pub async fn remove(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
    Path(id): Path<String>,
) -> AppResult<()> {
    let (_, roles) = load_account(&state.db, &login_id).await?;
    ensure_staff(&roles)?;
    delete_user(&state, &id).await?;
    Ok(Json(crate::error::ApiResponse::ok(())))
}

pub async fn remove_many(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
    Json(payload): Json<BulkIds>,
) -> AppResult<()> {
    let (_, roles) = load_account(&state.db, &login_id).await?;
    ensure_staff(&roles)?;
    for id in payload.ids {
        delete_user(&state, &id).await?;
    }
    Ok(Json(crate::error::ApiResponse::ok(())))
}

async fn delete_user(state: &AppState, id: &str) -> Result<(), AppError> {
    user_role::Entity::delete_many()
        .filter(user_role::Column::UserId.eq(id))
        .exec(&state.db)
        .await?;
    user_setting::Entity::delete_many()
        .filter(user_setting::Column::UserId.eq(id))
        .exec(&state.db)
        .await?;
    user::Entity::delete_by_id(id.to_owned())
        .exec(&state.db)
        .await?;
    Ok(())
}

async fn replace_access_role(
    state: &AppState,
    user_id: &str,
    business_role: &str,
) -> Result<(), AppError> {
    let access_role_id = match business_role {
        "superadmin" => 1,
        "admin" => 2,
        _ => 3,
    };
    user_role::Entity::delete_many()
        .filter(user_role::Column::UserId.eq(user_id))
        .exec(&state.db)
        .await?;
    user_role::ActiveModel {
        user_id: Set(user_id.to_owned()),
        role_id: Set(access_role_id),
    }
    .insert(&state.db)
    .await?;
    Ok(())
}

async fn ensure_settings(state: &AppState, user_id: &str) -> Result<(), AppError> {
    let existing = user_setting::Entity::find_by_id(user_id.to_owned())
        .one(&state.db)
        .await?;
    if existing.is_some() {
        return Ok(());
    }
    user_setting::ActiveModel {
        user_id: Set(user_id.to_owned()),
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
        updated_at: Set(Utc::now()),
    }
    .insert(&state.db)
    .await?;
    Ok(())
}

fn to_dto(account: user::Model) -> UserDto {
    UserDto {
        id: account.id,
        first_name: account.first_name,
        last_name: account.last_name,
        username: account.username,
        email: account.email,
        phone_number: account.phone_number,
        status: account.status,
        role: account.role,
        created_at: account.created_at,
        updated_at: account.updated_at,
    }
}
