use sqlx::{AnyPool, Row};
use std::time::Duration;
use anyhow::{Result, Context};
use tracing::info;

#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub connect_timeout: Duration,
    pub idle_timeout: Duration,
    pub max_lifetime: Duration,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            url: String::new(),
            max_connections: 10,
            min_connections: 1,
            connect_timeout: Duration::from_secs(30),
            idle_timeout: Duration::from_secs(600), // 10 minutes
            max_lifetime: Duration::from_secs(1800), // 30 minutes
        }
    }
}

#[derive(Debug, Clone)]
pub struct DatabasePool {
    pool: AnyPool,
    config: DatabaseConfig,
}

impl DatabasePool {
    /// Create a new database connection pool
    pub async fn new(config: DatabaseConfig) -> Result<Self> {
        // Explicitly install drivers for sqlx::any
        sqlx::any::install_default_drivers();

        info!("Creating database connection pool with URL: {}",
              mask_credentials(&config.url));

        let pool = sqlx::any::AnyPoolOptions::new()
            .max_connections(config.max_connections)
            .min_connections(config.min_connections)
            .acquire_timeout(config.connect_timeout)
            .idle_timeout(Some(config.idle_timeout))
            .max_lifetime(Some(config.max_lifetime))
            .connect(&config.url)
            .await
            .context("Failed to create database connection pool")?;

        info!("Database connection pool created successfully");

        Ok(Self { pool, config })
    }

    /// Get a reference to the underlying pool
    pub fn pool(&self) -> &AnyPool {
        &self.pool
    }

    /// Get the database configuration
    pub fn config(&self) -> &DatabaseConfig {
        &self.config
    }

    /// Test the database connection
    pub async fn test_connection(&self) -> Result<()> {
        info!("Testing database connection");

        let row = sqlx::query("SELECT 1 as test")
            .fetch_one(&self.pool)
            .await
            .context("Failed to execute test query")?;

        let test_value: i32 = row.try_get("test")
            .context("Failed to get test value from query result")?;

        if test_value != 1 {
            return Err(anyhow::anyhow!("Test query returned unexpected value: {}", test_value));
        }

        info!("Database connection test successful");
        Ok(())
    }

    /// Get connection pool statistics
    pub fn stats(&self) -> PoolStats {
        PoolStats {
            size: self.pool.size(),
            idle: self.pool.num_idle(),
            max_connections: self.config.max_connections,
        }
    }

    /// Close the connection pool
    pub async fn close(&self) {
        info!("Closing database connection pool");
        self.pool.close().await;
        info!("Database connection pool closed");
    }
}

#[derive(Debug)]
pub struct PoolStats {
    pub size: u32,
    pub idle: usize,
    pub max_connections: u32,
}

impl PoolStats {
    pub fn active_connections(&self) -> usize {
        self.size as usize - self.idle
    }

    pub fn utilization_percent(&self) -> f64 {
        (self.size as f64 / self.max_connections as f64) * 100.0
    }
}

/// Mask sensitive information in database URLs for logging
fn mask_credentials(url: &str) -> String {
    if let Ok(parsed) = url::Url::parse(url) {
        let mut masked = parsed.clone();
        if parsed.password().is_some() {
            let _ = masked.set_password(Some("***"));
        }
        masked.to_string()
    } else {
        "***invalid_url***".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mask_credentials() {
        let url = "postgresql://user:password@localhost:5432/firefly";
        let masked = mask_credentials(url);
        assert!(masked.contains("***"));
        assert!(!masked.contains("password"));
    }

    #[test]
    fn test_pool_stats() {
        let stats = PoolStats {
            size: 5,
            idle: 2,
            max_connections: 10,
        };

        assert_eq!(stats.active_connections(), 3);
        assert_eq!(stats.utilization_percent(), 50.0);
    }

    #[test]
    fn test_database_config_default() {
        let config = DatabaseConfig::default();
        assert_eq!(config.max_connections, 10);
        assert_eq!(config.min_connections, 1);
        assert_eq!(config.connect_timeout, Duration::from_secs(30));
    }
}
