// Configuration management module
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server_host: String,
    pub server_port: u16,
    pub server_workers: usize,
    pub environment: String,
    pub database_url: String,
    pub database_pool_size: u32,
    pub database_min_idle: u32,
    pub database_auto_migrate: bool,
    pub redis_url: String,
    pub stellar_network: String,
    pub stellar_horizon_url: String,
    pub soroban_rpc_url: String,
    pub jwt_secret: String,
    pub jwt_expiry: u64,
    pub cors_origins: String,
    pub log_level: String,
    pub enable_metrics: bool,
}

impl Config {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Config {
            server_host: env::var("SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            server_port: env::var("SERVER_PORT")
                .unwrap_or_else(|_| "8000".to_string())
                .parse()?,
            server_workers: env::var("SERVER_WORKERS")
                .unwrap_or_else(|_| "4".to_string())
                .parse()?,
            environment: env::var("ENVIRONMENT").unwrap_or_else(|_| "development".to_string()),
            database_url: env::var("DATABASE_URL")?,
            database_pool_size: env::var("DATABASE_POOL_SIZE")
                .unwrap_or_else(|_| "20".to_string())
                .parse()?,
            database_min_idle: env::var("DATABASE_MIN_IDLE")
                .unwrap_or_else(|_| "5".to_string())
                .parse()?,
            database_auto_migrate: env::var("DATABASE_AUTO_MIGRATE")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
            redis_url: env::var("REDIS_URL")?,
            stellar_network: env::var("STELLAR_NETWORK").unwrap_or_else(|_| "testnet".to_string()),
            stellar_horizon_url: env::var("STELLAR_HORIZON_URL")
                .unwrap_or_else(|_| "https://horizon-testnet.stellar.org".to_string()),
            soroban_rpc_url: env::var("SOROBAN_RPC_URL")
                .unwrap_or_else(|_| "https://soroban-testnet.stellar.org".to_string()),
            jwt_secret: env::var("JWT_SECRET")?,
            jwt_expiry: env::var("JWT_EXPIRY")
                .unwrap_or_else(|_| "86400".to_string())
                .parse()?,
            cors_origins: env::var("CORS_ORIGINS")
                .unwrap_or_else(|_| "http://localhost:3000".to_string()),
            log_level: env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_string()),
            enable_metrics: env::var("ENABLE_METRICS")
                .unwrap_or_else(|_| "true".to_string())
                .parse()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_defaults() {
        // This would require environment variables to be set
        // In tests, we typically mock or use test-specific env setup
    }
}
