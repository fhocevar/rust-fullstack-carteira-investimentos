use axum::Router;
use sqlx::{postgres::PgPoolOptions, PgPool};
use tokio::net::TcpListener;
use tracing::info;

use crate::routes;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub jwt_secret: String,
    pub admin_secret: String,
    pub origin: String,
    pub cookie_secure: bool,
}

impl AppState {
    async fn new() -> color_eyre::Result<Self> {
        let database_url = std::env::var("DATABASE_URL")?;
        let jwt_secret = required_secret("JWT_SECRET")?;
        let admin_secret = required_secret("ADMIN_SECRET")?;
        let origin = std::env::var("APP_ORIGIN").unwrap_or_else(|_| "http://localhost:3000".into());
        let cookie_secure = matches!(std::env::var("COOKIE_SECURE").as_deref(), Ok("true"));
        let db = PgPoolOptions::new().max_connections(5).connect(&database_url).await?;
        sqlx::migrate!().run(&db).await?;
        if matches!(std::env::var("SEED_DEMO").as_deref(), Ok("true")) {
            sqlx::query(include_str!("../scripts/seed.sql")).execute(&db).await?;
        }
        Ok(Self { db, jwt_secret, admin_secret, origin, cookie_secure })
    }
}

fn required_secret(name: &str) -> color_eyre::Result<String> {
    let secret = std::env::var(name)?;
    color_eyre::eyre::ensure!(
        secret.len() >= 32 && !secret.starts_with("CHANGE_ME"),
        "{name}: gere uma chave aleatoria com scripts/setup.ps1 ou scripts/setup.sh"
    );
    Ok(secret)
}

pub struct App;

impl App {
    pub async fn start() -> color_eyre::Result<()> {
        tracing_subscriber::fmt::init();
        // .env e opcional em containers: as variaveis podem vir do ambiente.
        dotenvy::dotenv().ok();
        let state = AppState::new().await?;
        let bind = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into());
        let listener = TcpListener::bind(&bind).await?;
        let router = Router::new()
            .nest("/api", routes::api::router())
            .merge(routes::frontend::router())
            .with_state(state);
        info!("Aplicacao disponivel em http://{}", bind);
        axum::serve(listener, router).await?;
        Ok(())
    }
}
