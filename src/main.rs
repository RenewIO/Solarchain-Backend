use axum::{
    extract::DefaultBodyLimit,
    http::StatusCode,
    middleware,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use tower_http::{
    compression::CompressionLayer,
    cors::CorsLayer,
    trace::TraceLayer,
};
use tracing::{error, info};

mod config;
mod models;
mod handlers;
mod services;
mod blockchain;
mod db;
mod utils;

use config::Config;

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    pub db_pool: sqlx::PgPool,
    pub redis_client: redis::Client,
    pub config: Arc<Config>,
}

/// Health check response
#[derive(serde::Serialize)]
struct HealthResponse {
    status: String,
    timestamp: String,
    version: String,
}

/// Status response with service details
#[derive(serde::Serialize)]
struct StatusResponse {
    status: String,
    database: String,
    cache: String,
    blockchain: String,
    uptime_seconds: u64,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_target(false)
        .init();

    info!("Starting SolarChain Backend API");

    // Load configuration
    let config = Config::from_env()?;
    info!("Configuration loaded: environment={}", config.environment);

    // Initialize database connection pool
    let database_url = &config.database_url;
    let db_pool = PgPoolOptions::new()
        .max_connections(config.database_pool_size)
        .connect(database_url)
        .await?;
    info!("Database connected successfully");

    // Run migrations
    if config.database_auto_migrate {
        sqlx::migrate!("./migrations")
            .run(&db_pool)
            .await?;
        info!("Database migrations completed");
    }

    // Initialize Redis client
    let redis_client = redis::Client::open(config.redis_url.clone())?;
    info!("Redis client initialized");

    // Create application state
    let state = AppState {
        db_pool: db_pool.clone(),
        redis_client,
        config: Arc::new(config.clone()),
    };

    // Build router
    let app = create_router(state.clone());

    // Start server
    let addr = format!("{}:{}", config.server_host, config.server_port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    info!("Server listening on http://{}", addr);

    axum::serve(listener, app).await?;

    Ok(())
}

/// Create the Axum application router
fn create_router(state: AppState) -> Router {
    Router::new()
        // Health and status endpoints (public)
        .route("/health", get(health_check))
        .route("/status", get(status_check))
        
        // Campaigns endpoints
        .route("/campaigns", get(handlers::campaigns::list_campaigns))
        .route("/campaigns", post(handlers::campaigns::create_campaign))
        .route("/campaigns/:id", get(handlers::campaigns::get_campaign))
        .route("/campaigns/:id", axum::routing::patch(handlers::campaigns::update_campaign))
        
        // Contributions endpoints
        .route("/contributions", post(handlers::contributions::create_contribution))
        .route("/contributions/:id", get(handlers::contributions::get_contribution))
        .route("/campaigns/:id/contributions", get(handlers::contributions::list_campaign_contributions))
        
        // Analytics endpoints
        .route("/campaigns/:id/analytics", get(handlers::analytics::get_campaign_analytics))
        .route("/leaderboard", get(handlers::analytics::get_leaderboard))
        
        // Wallet endpoints
        .route("/wallet/connect", post(handlers::wallet::connect_wallet))
        .route("/wallet/verify", post(handlers::wallet::verify_signature))
        
        // Metrics endpoint (Prometheus)
        .route("/metrics", get(handlers::metrics::get_metrics))
        
        // Layers
        .layer(DefaultBodyLimit::max(10485760)) // 10MB
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .layer(middleware::from_fn(logger_middleware))
        
        .with_state(state)
        .fallback(handle_404)
}

/// Health check endpoint
async fn health_check() -> impl IntoResponse {
    let response = HealthResponse {
        status: "healthy".to_string(),
        timestamp: chrono::Utc::now().to_rfc3339(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    };
    (StatusCode::OK, Json(response))
}

/// Status check endpoint
async fn status_check() -> impl IntoResponse {
    let response = StatusResponse {
        status: "running".to_string(),
        database: "connected".to_string(),
        cache: "connected".to_string(),
        blockchain: "connected".to_string(),
        uptime_seconds: std::env::var("UPTIME_SECONDS")
            .unwrap_or("0".to_string())
            .parse()
            .unwrap_or(0),
    };
    (StatusCode::OK, Json(response))
}

/// Logging middleware
async fn logger_middleware(
    req: axum::http::Request<axum::body::Body>,
    next: axum::middleware::Next,
) -> axum::middleware::Next {
    let method = req.method().clone();
    let uri = req.uri().clone();
    
    info!("{} {}", method, uri);
    
    next.run(req).await
}

/// 404 handler
async fn handle_404() -> impl IntoResponse {
    (
        StatusCode::NOT_FOUND,
        Json(json!({
            "error": {
                "code": "NOT_FOUND",
                "message": "Endpoint not found"
            }
        })),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_response_structure() {
        let response = HealthResponse {
            status: "healthy".to_string(),
            timestamp: "2026-05-11T10:00:00Z".to_string(),
            version: "0.1.0".to_string(),
        };

        assert_eq!(response.status, "healthy");
    }
}
