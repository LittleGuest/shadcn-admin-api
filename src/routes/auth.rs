use axum::{
    Json,
    extract::{Path, State},
};
use chrono::{Duration, Utc};
use sa_token_plugin_axum::{LoginIdExtractor, SaTokenExtractor, StpUtil};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, Set,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::AppState;
use crate::auth::{AuthUserDto, login_account, load_account, require_any_role, role_codes, user_dto};
use crate::entities::{
    qr_login_session, user, user_role, user_setting, verification_code,
};
use crate::error::{AppError, AppResult};
use crate::password::{hash_password, verify_password};

const OTP_PURPOSE: &str = "otp";
const SMS_PURPOSE: &str = "sms";

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct ForgotPasswordRequest {
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct OtpVerifyRequest {
    pub email: String,
    #[serde(alias = "otp")]
    pub code: String,
}

#[derive(Debug, Deserialize)]
pub struct SmsSendRequest {
    pub mobile: String,
}

#[derive(Debug, Deserialize)]
pub struct CodeLoginRequest {
    pub mobile: String,
    pub code: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: AuthUserDto,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeResponse {
    pub target: String,
    pub expires_in: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dev_code: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QrCreateResponse {
    pub id: String,
    pub url: String,
    pub expires_at: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QrStatusResponse {
    pub status: String,
    pub expires_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<AuthUserDto>,
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> AppResult<LoginResponse> {
    let email = payload.email.trim().to_lowercase();
    let account = user::Entity::find()
        .filter(user::Column::Email.eq(&email))
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid email or password".into()))?;

    if account.status != "active" {
        return Err(AppError::Forbidden("This account is not active".into()));
    }
    if !verify_password(&payload.password, &account.password_hash) {
        return Err(AppError::Unauthorized("Invalid email or password".into()));
    }

    let (token, user) =
        login_account(&state.db, state.config.token_timeout, account).await?;
    Ok(Json(crate::error::ApiResponse::ok(LoginResponse {
        token,
        user,
    })))
}

pub async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> AppResult<LoginResponse> {
    let email = payload.email.trim().to_lowercase();
    if !email.contains('@') {
        return Err(AppError::BadRequest("A valid email address is required".into()));
    }
    if payload.password.len() < 7 {
        return Err(AppError::BadRequest(
            "The password must be at least 7 characters long".into(),
        ));
    }

    let existing = user::Entity::find()
        .filter(user::Column::Email.eq(&email))
        .one(&state.db)
        .await?;
    if existing.is_some() {
        return Err(AppError::Conflict("This email is already registered".into()));
    }

    let now = Utc::now();
    let local = email.split('@').next().unwrap_or("user");
    let username = format!("{local}.{}", &Uuid::new_v4().simple().to_string()[..6]);
    let real_name = local.replace(['.', '_', '-'], " ");
    let total = user::Entity::find().count(&state.db).await.unwrap_or(0) + 1;

    let account = user::ActiveModel {
        id: Set(Uuid::new_v4().to_string()),
        account_no: Set(format!("ACC{total:04}")),
        username: Set(username),
        first_name: Set(real_name.clone()),
        last_name: Set(String::new()),
        email: Set(email),
        phone_number: Set(String::new()),
        avatar: Set(None),
        password_hash: Set(hash_password(&payload.password)?),
        status: Set("active".into()),
        role: Set("manager".into()),
        real_name: Set(real_name),
        introduction: Set(Some("New account created through the sign-up form.".into())),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&state.db)
    .await?;

    user_role::ActiveModel {
        user_id: Set(account.id.clone()),
        role_id: Set(3),
    }
    .insert(&state.db)
    .await?;

    user_setting::ActiveModel {
        user_id: Set(account.id.clone()),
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
        updated_at: Set(now),
    }
    .insert(&state.db)
    .await?;

    let (token, user) =
        login_account(&state.db, state.config.token_timeout, account).await?;
    Ok(Json(crate::error::ApiResponse::ok(LoginResponse {
        token,
        user,
    })))
}

pub async fn me(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
) -> AppResult<AuthUserDto> {
    let (account, roles) = load_account(&state.db, &login_id).await?;
    Ok(Json(crate::error::ApiResponse::ok(user_dto(
        account,
        roles,
        state.config.token_timeout,
    ))))
}

pub async fn logout(
    _state: State<AppState>,
    SaTokenExtractor(token): SaTokenExtractor,
) -> AppResult<()> {
    StpUtil::logout(&token)
        .await
        .map_err(|error| AppError::Internal(anyhow::anyhow!(error)))?;
    Ok(Json(crate::error::ApiResponse::ok(())))
}

pub async fn refresh(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
    SaTokenExtractor(token): SaTokenExtractor,
) -> AppResult<LoginResponse> {
    StpUtil::renew_timeout(&token, state.config.token_timeout)
        .await
        .map_err(|error| AppError::Internal(anyhow::anyhow!(error)))?;
    let (account, roles) = load_account(&state.db, &login_id).await?;
    let user = user_dto(account, roles, state.config.token_timeout);
    Ok(Json(crate::error::ApiResponse::ok(LoginResponse {
        token: token.as_str().to_owned(),
        user,
    })))
}

pub async fn forgot_password(
    State(state): State<AppState>,
    Json(payload): Json<ForgotPasswordRequest>,
) -> AppResult<CodeResponse> {
    let email = payload.email.trim().to_lowercase();
    user::Entity::find()
        .filter(user::Column::Email.eq(&email))
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("No account uses this email address".into()))?;

    let code = issue_code(&state, &email, OTP_PURPOSE).await?;
    Ok(Json(crate::error::ApiResponse::ok(CodeResponse {
        target: email,
        expires_in: 600,
        dev_code: state.config.expose_dev_codes.then_some(code),
    })))
}

pub async fn verify_otp(
    State(state): State<AppState>,
    Json(payload): Json<OtpVerifyRequest>,
) -> AppResult<LoginResponse> {
    let email = payload.email.trim().to_lowercase();
    consume_code(&state, &email, OTP_PURPOSE, payload.code.trim()).await?;

    let account = user::Entity::find()
        .filter(user::Column::Email.eq(&email))
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("No account uses this email address".into()))?;
    let (token, user) =
        login_account(&state.db, state.config.token_timeout, account).await?;
    Ok(Json(crate::error::ApiResponse::ok(LoginResponse {
        token,
        user,
    })))
}

pub async fn send_sms_code(
    State(state): State<AppState>,
    Json(payload): Json<SmsSendRequest>,
) -> AppResult<CodeResponse> {
    let mobile = normalize_mobile(&payload.mobile)?;
    find_by_mobile(&state, &mobile).await?;

    let code = issue_code(&state, &mobile, SMS_PURPOSE).await?;
    Ok(Json(crate::error::ApiResponse::ok(CodeResponse {
        target: mobile,
        expires_in: 300,
        dev_code: state.config.expose_dev_codes.then_some(code),
    })))
}

pub async fn code_login(
    State(state): State<AppState>,
    Json(payload): Json<CodeLoginRequest>,
) -> AppResult<LoginResponse> {
    let mobile = normalize_mobile(&payload.mobile)?;
    consume_code(&state, &mobile, SMS_PURPOSE, payload.code.trim()).await?;

    let account = find_by_mobile(&state, &mobile).await?;
    let (token, user) =
        login_account(&state.db, state.config.token_timeout, account).await?;
    Ok(Json(crate::error::ApiResponse::ok(LoginResponse {
        token,
        user,
    })))
}

pub async fn create_qr(
    State(state): State<AppState>,
) -> AppResult<QrCreateResponse> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now();
    let expires_at = now + Duration::minutes(5);
    qr_login_session::ActiveModel {
        id: Set(id.clone()),
        status: Set("pending".into()),
        user_id: Set(None),
        token: Set(None),
        expires_at: Set(expires_at),
        created_at: Set(now),
    }
    .insert(&state.db)
    .await?;

    Ok(Json(crate::error::ApiResponse::ok(QrCreateResponse {
        url: format!(
            "{}/qrcode-login?ticket={id}",
            state.config.frontend_url.trim_end_matches('/')
        ),
        id,
        expires_at: expires_at.timestamp_millis(),
    })))
}

pub async fn poll_qr(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<QrStatusResponse> {
    let ticket = qr_login_session::Entity::find_by_id(id.clone())
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("This QR code has expired".into()))?;

    let now = Utc::now();
    if ticket.status == "pending" && ticket.expires_at < now {
        qr_login_session::ActiveModel {
            id: Set(ticket.id.clone()),
            status: Set("expired".into()),
            ..Default::default()
        }
        .update(&state.db)
        .await?;
        return Ok(Json(crate::error::ApiResponse::ok(QrStatusResponse {
            status: "expired".into(),
            expires_at: ticket.expires_at.timestamp_millis(),
            token: None,
            user: None,
        })));
    }

    let user = if ticket.status == "confirmed" {
        match &ticket.user_id {
            Some(user_id) => {
                let account = user::Entity::find_by_id(user_id.clone())
                    .one(&state.db)
                    .await?;
                match account {
                    Some(account) => {
                        let roles = role_codes(&state.db, &account.id).await?;
                        Some(user_dto(account, roles, state.config.token_timeout))
                    }
                    None => None,
                }
            }
            None => None,
        }
    } else {
        None
    };

    Ok(Json(crate::error::ApiResponse::ok(QrStatusResponse {
        status: ticket.status,
        expires_at: ticket.expires_at.timestamp_millis(),
        token: ticket.token,
        user,
    })))
}

pub async fn confirm_qr(
    State(state): State<AppState>,
    Path(id): Path<String>,
    LoginIdExtractor(login_id): LoginIdExtractor,
    SaTokenExtractor(token): SaTokenExtractor,
) -> AppResult<()> {
    let ticket = qr_login_session::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("This QR code has expired".into()))?;
    if ticket.status != "pending" {
        return Err(AppError::BadRequest(
            "This QR code can no longer be confirmed".into(),
        ));
    }
    if ticket.expires_at < Utc::now() {
        return Err(AppError::BadRequest("This QR code has expired".into()));
    }
    let account = user::Entity::find_by_id(login_id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Session account no longer exists".into()))?;

    qr_login_session::ActiveModel {
        id: Set(ticket.id),
        status: Set("confirmed".into()),
        user_id: Set(Some(account.id)),
        token: Set(Some(token.as_str().to_owned())),
        ..Default::default()
    }
    .update(&state.db)
    .await?;
    Ok(Json(crate::error::ApiResponse::ok(())))
}

pub async fn codes(
    State(state): State<AppState>,
    LoginIdExtractor(login_id): LoginIdExtractor,
) -> AppResult<Vec<String>> {
    let roles = role_codes(&state.db, &login_id).await?;
    let mut codes = Vec::new();
    for role in roles {
        let list: &[&str] = match role.as_str() {
            "super" => &["AC_100100", "AC_100110", "AC_100120", "AC_100010"],
            "admin" => &["AC_100010", "AC_100020", "AC_100030"],
            _ => &["AC_1000001", "AC_1000002"],
        };
        codes.extend(list.iter().map(|code| (*code).to_owned()));
    }
    Ok(Json(crate::error::ApiResponse::ok(codes)))
}

pub fn ensure_staff(roles: &[String]) -> Result<(), AppError> {
    require_any_role(roles, &["super", "admin"])
}

async fn issue_code(state: &AppState, target: &str, purpose: &str) -> Result<String, AppError> {
    let now = Utc::now();
    verification_code::Entity::update_many()
        .set(verification_code::ActiveModel {
            used: Set(true),
            ..Default::default()
        })
        .filter(verification_code::Column::Target.eq(target))
        .filter(verification_code::Column::Purpose.eq(purpose))
        .filter(verification_code::Column::Used.eq(false))
        .exec(&state.db)
        .await?;

    let code = format!("{:06}", Uuid::new_v4().as_u128() % 1_000_000);
    verification_code::ActiveModel {
        id: sea_orm::ActiveValue::NotSet,
        target: Set(target.to_owned()),
        purpose: Set(purpose.to_owned()),
        code: Set(code.clone()),
        expires_at: Set(now + Duration::minutes(10)),
        used: Set(false),
        created_at: Set(now),
    }
    .insert(&state.db)
    .await?;
    Ok(code)
}

async fn consume_code(
    state: &AppState,
    target: &str,
    purpose: &str,
    code: &str,
) -> Result<(), AppError> {
    let record = verification_code::Entity::find()
        .filter(verification_code::Column::Target.eq(target))
        .filter(verification_code::Column::Purpose.eq(purpose))
        .filter(verification_code::Column::Code.eq(code))
        .filter(verification_code::Column::Used.eq(false))
        .filter(verification_code::Column::ExpiresAt.gt(Utc::now()))
        .order_by_desc(verification_code::Column::Id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::BadRequest("The verification code is invalid or expired".into()))?;

    verification_code::ActiveModel {
        id: Set(record.id),
        used: Set(true),
        ..Default::default()
    }
    .update(&state.db)
    .await?;
    Ok(())
}

fn normalize_mobile(value: &str) -> Result<String, AppError> {
    let digits: String = value.chars().filter(char::is_ascii_digit).collect();
    if digits.len() < 11 {
        return Err(AppError::BadRequest("A valid mobile number is required".into()));
    }
    Ok(digits[digits.len() - 11..].to_owned())
}

async fn find_by_mobile(state: &AppState, mobile: &str) -> Result<user::Model, AppError> {
    user::Entity::find()
        .filter(user::Column::PhoneNumber.like(format!("%{mobile}")))
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("No account uses this mobile number".into()))
}
