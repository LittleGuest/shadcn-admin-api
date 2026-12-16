use std::env;

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub database_url: String,
    pub server_addr: String,
    pub cors_origins: Vec<String>,
    pub token_timeout: i64,
    pub seed_data: bool,
    pub frontend_url: String,
    pub expose_dev_codes: bool,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            database_url: env_or(
                "DATABASE_URL",
                "sqlite://shadcn-admin.db?mode=rwc",
            ),
            server_addr: env_or("SERVER_ADDR", "127.0.0.1:8080"),
            cors_origins: env_or(
                "CORS_ORIGINS",
                "http://localhost:5173,http://127.0.0.1:5173,http://localhost:4173,http://127.0.0.1:4173",
            )
            .split(',')
            .map(str::trim)
            .filter(|origin| !origin.is_empty())
            .map(ToOwned::to_owned)
            .collect(),
            token_timeout: env_or("SA_TOKEN_TIMEOUT", "86400")
                .parse()
                .unwrap_or(86_400),
            seed_data: env_or("SEED_DATA", "true") != "false",
            frontend_url: env_or("FRONTEND_URL", "http://localhost:5173"),
            expose_dev_codes: env_or("EXPOSE_DEV_CODES", "true") != "false",
        }
    }
}

fn env_or(key: &str, fallback: &str) -> String {
    env::var(key)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| fallback.to_owned())
}
