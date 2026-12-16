mod auth;
mod config;
mod db;
mod entities;
mod error;
mod migrations;
mod password;
mod routes;
mod seed;
mod storage;

use std::sync::Arc;

use axum::{
    Json,
    Router,
    http::{HeaderValue, Method, header},
    routing::{delete, get, patch, post},
};
use sa_token_plugin_axum::{SaTokenLayer, SaTokenState, sa_token_core::router::PathAuthConfig};
use sea_orm::DatabaseConnection;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::EnvFilter;

use config::AppConfig;
use migrations::Migrator;
use sea_orm_migration::MigratorTrait;

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub config: Arc<AppConfig>,
    pub token: SaTokenState,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,tower_http=info".into()),
        )
        .init();

    let config = AppConfig::from_env();
    let db = db::connect(&config.database_url).await?;
    Migrator::up(&db, None).await?;
    if config.seed_data {
        seed::run(&db).await?;
    }

    let token = auth::token_state(&config);
    let state = AppState {
        db,
        config: Arc::new(config),
        token: token.clone(),
    };

    let cors = build_cors(&state.config.cors_origins)?;
    let path_auth = PathAuthConfig::new()
        .include(vec!["/api/**".into()])
        .exclude(vec![
            "/api/health".into(),
            "/api/auth/login".into(),
            "/api/auth/register".into(),
            "/api/auth/forgot-password".into(),
            "/api/auth/otp/verify".into(),
            "/api/auth/sms/send".into(),
            "/api/auth/code-login".into(),
            "/api/auth/qrcode".into(),
            "/api/auth/qrcode/**".into(),
        ]);

    let app = build_router(state)
        .layer(SaTokenLayer::with_path_auth(token, path_auth))
        .layer(TraceLayer::new_for_http())
        .layer(cors);

    let addr = state_addr();
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("shadcn-admin-api listening on {addr}");
    axum::serve(listener, app).await?;
    Ok(())
}

fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/auth/login", post(routes::auth::login))
        .route("/api/auth/register", post(routes::auth::register))
        .route("/api/auth/logout", post(routes::auth::logout))
        .route("/api/auth/refresh", post(routes::auth::refresh))
        .route("/api/auth/me", get(routes::auth::me))
        .route("/api/auth/codes", get(routes::auth::codes))
        .route("/api/auth/forgot-password", post(routes::auth::forgot_password))
        .route("/api/auth/otp/verify", post(routes::auth::verify_otp))
        .route("/api/auth/sms/send", post(routes::auth::send_sms_code))
        .route("/api/auth/code-login", post(routes::auth::code_login))
        .route("/api/auth/qrcode", post(routes::auth::create_qr))
        .route("/api/auth/qrcode/{id}", get(routes::auth::poll_qr))
        .route(
            "/api/auth/qrcode/{id}/confirm",
            post(routes::auth::confirm_qr),
        )
        .route("/api/menu/all", get(routes::menu::menu_tree))
        .route(
            "/api/users",
            get(routes::users::list)
                .post(routes::users::create)
                .delete(routes::users::remove_many),
        )
        .route("/api/users/invite", post(routes::users::invite))
        .route(
            "/api/users/{id}",
            patch(routes::users::update).delete(routes::users::remove),
        )
        .route(
            "/api/tasks",
            get(routes::tasks::list).post(routes::tasks::create),
        )
        .route("/api/tasks/import", post(routes::tasks::import))
        .route(
            "/api/tasks/{id}",
            patch(routes::tasks::update).delete(routes::tasks::remove),
        )
        .route("/api/tasks/bulk-delete", post(routes::tasks::remove_many))
        .route("/api/apps", get(routes::apps::list))
        .route(
            "/api/apps/{id}/connection",
            patch(routes::apps::set_connection),
        )
        .route(
            "/api/chats/conversations",
            get(routes::chats::conversations).post(routes::chats::create_conversation),
        )
        .route(
            "/api/chats/conversations/{id}/messages",
            post(routes::chats::send_message),
        )
        .route(
            "/api/notifications",
            get(routes::notifications::list).delete(routes::notifications::clear),
        )
        .route(
            "/api/notifications/read-all",
            post(routes::notifications::mark_all_read),
        )
        .route(
            "/api/notifications/{id}",
            delete(routes::notifications::remove),
        )
        .route(
            "/api/notifications/{id}/read",
            patch(routes::notifications::mark_read),
        )
        .route(
            "/api/dashboard/analytics",
            get(routes::dashboard::analytics),
        )
        .route(
            "/api/dashboard/workspace",
            get(routes::dashboard::workspace),
        )
        .route(
            "/api/workspace/todos/{id}",
            patch(routes::dashboard::toggle_todo),
        )
        .route(
            "/api/profile",
            get(routes::profile::get_profile).patch(routes::profile::update_profile),
        )
        .route(
            "/api/profile/password",
            patch(routes::profile::change_password),
        )
        .route(
            "/api/profile/settings",
            patch(routes::profile::update_settings),
        )
        .with_state(state)
}

fn build_cors(origins: &[String]) -> anyhow::Result<CorsLayer> {
    let parsed = origins
        .iter()
        .filter_map(|origin| HeaderValue::from_str(origin).ok())
        .collect::<Vec<_>>();
    Ok(CorsLayer::new()
        .allow_origin(parsed)
        .allow_credentials(true)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE, header::ACCEPT]))
}

fn state_addr() -> String {
    std::env::var("SERVER_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_owned())
}

async fn health() -> Json<crate::error::ApiResponse<serde_json::Value>> {
    Json(crate::error::ApiResponse {
        code: 0,
        data: Some(serde_json::json!({ "status": "ok" })),
        message: "ok".to_owned(),
    })
}
