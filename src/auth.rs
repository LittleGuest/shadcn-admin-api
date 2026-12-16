use std::sync::Arc;

use chrono::Utc;
use sa_token_plugin_axum::{SaTokenState, StpUtil};
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use serde::Serialize;

use crate::config::AppConfig;
use crate::entities::{role, user, user_role};
use crate::error::AppError;
use crate::storage::MokaStorage;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthUserDto {
    pub id: String,
    pub account_no: String,
    pub username: String,
    pub email: String,
    pub role: Vec<String>,
    pub exp: i64,
    pub real_name: String,
    pub first_name: String,
    pub last_name: String,
    pub avatar: Option<String>,
    pub phone_number: String,
    pub status: String,
    pub introduction: Option<String>,
}

pub fn token_state(config: &AppConfig) -> SaTokenState {
    SaTokenState::builder()
        .storage(Arc::new(MokaStorage::new()))
        .timeout(config.token_timeout)
        .auto_renew(true)
        .token_name("Authorization")
        .token_prefix("Bearer ")
        .is_read_cookie(false)
        .is_read_body(false)
        .build()
}

pub async fn load_account(
    db: &DatabaseConnection,
    login_id: &str,
) -> Result<(user::Model, Vec<String>), AppError> {
    let account = user::Entity::find_by_id(login_id.to_owned())
        .one(db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Session account no longer exists".into()))?;
    let roles = role_codes(db, &account.id).await?;
    Ok((account, roles))
}

pub async fn role_codes(db: &DatabaseConnection, user_id: &str) -> Result<Vec<String>, AppError> {
    let links = user_role::Entity::find()
        .filter(user_role::Column::UserId.eq(user_id))
        .all(db)
        .await?;
    if links.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<i64> = links.iter().map(|link| link.role_id).collect();
    let roles = role::Entity::find()
        .filter(role::Column::Id.is_in(ids))
        .all(db)
        .await?;
    Ok(roles.into_iter().map(|role| role.code).collect())
}

pub fn user_dto(account: user::Model, roles: Vec<String>, timeout: i64) -> AuthUserDto {
    AuthUserDto {
        id: account.id,
        account_no: account.account_no,
        username: account.username,
        email: account.email,
        role: roles,
        exp: (Utc::now() + chrono::Duration::seconds(timeout)).timestamp_millis(),
        real_name: account.real_name,
        first_name: account.first_name,
        last_name: account.last_name,
        avatar: account.avatar,
        phone_number: account.phone_number,
        status: account.status,
        introduction: account.introduction,
    }
}

pub async fn login_account(
    db: &DatabaseConnection,
    timeout: i64,
    account: user::Model,
) -> Result<(String, AuthUserDto), AppError> {
    let roles = role_codes(db, &account.id).await?;
    let token = StpUtil::login(account.id.clone())
        .await
        .map_err(|error| AppError::Internal(anyhow::anyhow!(error)))?;
    StpUtil::set_roles(account.id.clone(), roles.clone())
        .await
        .map_err(|error| AppError::Internal(anyhow::anyhow!(error)))?;
    let dto = user_dto(account, roles, timeout);
    Ok((token.as_str().to_owned(), dto))
}

pub fn require_any_role(roles: &[String], allowed: &[&str]) -> Result<(), AppError> {
    if allowed.iter().any(|role| roles.iter().any(|granted| granted == role)) {
        return Ok(());
    }
    Err(AppError::Forbidden(
        "This account does not have permission for the action".into(),
    ))
}
