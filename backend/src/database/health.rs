use sqlx::AnyPool;
use anyhow::{Result, Context};
use tracing::{info, error};
use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseHealth {
    pub status: HealthStatus,
    pub message: String,
    pub checked_at: DateTime<Utc>,
    pub response_time_ms: Option<u64>,
    pub pool_stats: Option<PoolHealthStats>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoolHealthStats {
    pub total_connections: u32,
    pub idle_connections: usize,
    pub active_connections: usize,
    pub max_connections: u32,
    pub utilization_percent: f64,
}

pub struct DatabaseHealthChecker {
    pool: AnyPool,
}

impl DatabaseHealthChecker {
    pub fn new(pool: AnyPool) -> Self {
        Self { pool }
    }

    /// Perform a comprehensive health check of the database connection
    pub async fn check_health(&self) -> DatabaseHealth {
        let start_time = std::time::Instant::now();
        let checked_at = Utc::now();

        match self.perform_health_check().await {
            Ok(response_time) => {
                info!("Database health check passed in {}ms", response_time);
                DatabaseHealth {
                    status: HealthStatus::Healthy,
                    message: "Database connection is healthy".to_string(),
                    checked_at,
                    response_time_ms: Some(response_time),
                    pool_stats: Some(self.get_pool_stats()),
                }
            }
            Err(e) => {
                error!("Database health check failed: {}", e);
                let response_time = start_time.elapsed().as_millis() as u64;
                DatabaseHealth {
                    status: HealthStatus::Unhealthy,
                    message: format!("Database connection failed: {}", e),
                    checked_at,
                    response_time_ms: Some(response_time),
                    pool_stats: Some(self.get_pool_stats()),
                }
            }
        }
    }

    /// Perform a quick liveness check
    pub async fn check_liveness(&self) -> Result<()> {
        sqlx::query("SELECT 1")
            .fetch_one(&self.pool)
            .await
            .context("Database liveness check failed")?;
        Ok(())
    }

    /// Perform a readiness check (more comprehensive than liveness)
    pub async fn check_readiness(&self) -> Result<()> {
        // Check basic connectivity
        self.check_liveness().await?;

        // Check if we can access core tables (basic schema validation)
        self.check_schema_access().await?;

        // Check pool health
        self.check_pool_health()?;

        Ok(())
    }

    /// Internal health check implementation
    async fn perform_health_check(&self) -> Result<u64> {
        let start_time = std::time::Instant::now();

        // Basic connectivity test
        sqlx::query("SELECT 1 as health_check")
            .fetch_one(&self.pool)
            .await
            .context("Failed to execute health check query")?;

        // Check if we can access the accounts table (core Firefly III table)
        sqlx::query("SELECT COUNT(*) as account_count FROM accounts LIMIT 1")
            .fetch_one(&self.pool)
            .await
            .context("Failed to access accounts table")?;

        let response_time = start_time.elapsed().as_millis() as u64;
        Ok(response_time)
    }

    /// Check if we can access core schema tables
    async fn check_schema_access(&self) -> Result<()> {
        // Test access to core Firefly III tables
        let core_tables = vec!["accounts", "transactions"];

        for table in core_tables {
            sqlx::query(&format!("SELECT 1 FROM {} LIMIT 1", table))
                .fetch_optional(&self.pool)
                .await
                .with_context(|| format!("Failed to access table: {}", table))?;
        }

        Ok(())
    }

    /// Check connection pool health
    fn check_pool_health(&self) -> Result<()> {
        let stats = self.get_pool_stats();

        // Check if pool is completely exhausted
        if stats.utilization_percent > 95.0 {
            return Err(anyhow::anyhow!(
                "Connection pool is nearly exhausted: {:.1}% utilization",
                stats.utilization_percent
            ));
        }

        // Check if we have any connections available
        if stats.total_connections == 0 {
            return Err(anyhow::anyhow!("No database connections available"));
        }

        Ok(())
    }

    /// Get connection pool statistics
    fn get_pool_stats(&self) -> PoolHealthStats {
        let size = self.pool.size();
        let idle = self.pool.num_idle();
        let active = size as usize - idle;
        
        // We need to get max_connections from somewhere - for now use a reasonable default
        let max_connections = 10; // This should come from configuration
        let utilization_percent = (size as f64 / max_connections as f64) * 100.0;

        PoolHealthStats {
            total_connections: size,
            idle_connections: idle,
            active_connections: active,
            max_connections,
            utilization_percent,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_status_serialization() {
        let health = DatabaseHealth {
            status: HealthStatus::Healthy,
            message: "All good".to_string(),
            checked_at: Utc::now(),
            response_time_ms: Some(50),
            pool_stats: None,
        };

        let serialized = serde_json::to_string(&health).unwrap();
        let deserialized: DatabaseHealth = serde_json::from_str(&serialized).unwrap();
        
        assert!(matches!(deserialized.status, HealthStatus::Healthy));
        assert_eq!(deserialized.message, "All good");
        assert_eq!(deserialized.response_time_ms, Some(50));
    }

    #[test]
    fn test_pool_health_stats() {
        let stats = PoolHealthStats {
            total_connections: 5,
            idle_connections: 2,
            active_connections: 3,
            max_connections: 10,
            utilization_percent: 50.0,
        };

        assert_eq!(stats.active_connections, 3);
        assert_eq!(stats.utilization_percent, 50.0);
    }
}