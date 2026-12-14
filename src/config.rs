use std::env;

pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub cookie_secure: bool,
}

impl Config {
    pub fn from_env() -> Config {
        Self {
            database_url: env::var("DATABASE_URL").expect("Database Url must be set"),
            port: env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(7878),
            cookie_secure: env::var("COOKIE_SECURE")
                .map(|v| v == "true")
                .unwrap_or(false)
        }
    }
}