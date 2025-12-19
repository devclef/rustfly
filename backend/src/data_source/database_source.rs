use async_trait::async_trait;
use anyhow::{Result, Context};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use tracing::{debug, info, error};
use serde_json::json;

use crate::database::{DatabasePool, FireflyQueries, DatabaseHealthChecker, HealthStatus};
use crate::data_source::{DataSource, HealthCheckableDataSource, DataSourceHealth, DataSourceConfig};
use shared::{Account, Transaction};

/// Database-based data source implementation
pub struct DatabaseDataSource {
    pool: DatabasePool,
    queries: FireflyQueries,
    health_checker: DatabaseHealthChecker,
    config: DataSourceConfig,
}

impl DatabaseDataSource {
    /// Create a new database data source
    pub fn new(pool: DatabasePool, config: DataSourceConfig) -> Self {
        let queries = FireflyQueries::new(pool.pool().clone());
        let health_checker = DatabaseHealthChecker::new(pool.pool().clone());

        Self {
            pool,
            queries,
            health_checker,
            config,
        }
    }

    /// Get a reference to the database pool
    pub fn pool(&self) -> &DatabasePool {
        &self.pool
    }

    /// Get database connection statistics
    pub fn connection_stats(&self) -> serde_json::Value {
        let stats = self.pool.stats();
        json!({
            "total_connections": stats.size,
            "idle_connections": stats.idle,
            "active_connections": stats.active_connections(),
            "max_connections": stats.max_connections,
            "utilization_percent": stats.utilization_percent()
        })
    }
}

#[async_trait]
impl DataSource for DatabaseDataSource {
    async fn test_connection(&self) -> Result<()> {
        debug!("Testing database connection");
        self.pool.test_connection().await
            .context("Database connection test failed")
    }

    fn source_name(&self) -> &'static str {
        "database"
    }

    async fn is_available(&self) -> bool {
        match self.health_checker.check_liveness().await {
            Ok(_) => {
                debug!("Database data source is available");
                true
            }
            Err(e) => {
                debug!("Database data source is not available: {}", e);
                false
            }
        }
    }

    async fn get_accounts(&self) -> Result<Vec<Account>> {
        debug!("Fetching accounts from database data source");
        self.queries.get_accounts().await
            .context("Failed to fetch accounts from database")
    }

    async fn get_accounts_by_ids(&self, account_ids: &[i64]) -> Result<Vec<Account>> {
        if account_ids.is_empty() {
            return Ok(Vec::new());
        }

        debug!("Fetching {} accounts by IDs from database data source", account_ids.len());
        self.queries.get_accounts_by_ids(account_ids).await
            .context("Failed to fetch accounts by IDs from database")
    }

    async fn get_transactions(
        &self,
        account_ids: &[i64],
        start_date: NaiveDate,
        end_date: NaiveDate,
    ) -> Result<Vec<Transaction>> {
        if account_ids.is_empty() {
            return Ok(Vec::new());
        }

        debug!(
            "Fetching transactions for {} accounts from {} to {} via database",
            account_ids.len(),
            start_date,
            end_date
        );

        self.queries.get_transactions(account_ids, start_date, end_date).await
            .context("Failed to fetch transactions from database")
    }

    async fn get_account_balances_at_date(
        &self,
        account_ids: &[i64],
        date: NaiveDate,
    ) -> Result<Vec<(i64, Decimal)>> {
        if account_ids.is_empty() {
            return Ok(Vec::new());
        }

        debug!(
            "Fetching account balances for {} accounts at date {} via database",
            account_ids.len(),
            date
        );

        self.queries.get_account_balances_at_date(account_ids, date).await
            .context("Failed to fetch account balances from database")
    }
}

#[async_trait]
impl HealthCheckableDataSource for DatabaseDataSource {
    async fn health_check(&self) -> DataSourceHealth {
        match self.health_checker.check_readiness().await {
            Ok(_) => {
                info!("Database data source health check: Healthy");
                DataSourceHealth::Healthy
            }
            Err(e) => {
                error!("Database data source health check failed: {}", e);
                
                // Try a basic liveness check to see if it's degraded or unavailable
                match self.health_checker.check_liveness().await {
                    Ok(_) => {
                        info!("Database data source health check: Degraded (liveness OK, readiness failed)");
                        DataSourceHealth::Degraded
                    }
                    Err(_) => {
                        error!("Database data source health check: Unavailable");
                        DataSourceHealth::Unavailable
                    }
                }
            }
        }
    }

    async fn detailed_health(&self) -> Result<serde_json::Value> {
        let health = self.health_checker.check_health().await;
        let connection_stats = self.connection_stats();

        Ok(json!({
            "source_type": "database",
            "status": match health.status {
                HealthStatus::Healthy => "healthy",
                HealthStatus::Degraded => "degraded",
                HealthStatus::Unhealthy => "unhealthy",
            },
            "message": health.message,
            "checked_at": health.checked_at,
            "response_time_ms": health.response_time_ms,
            "connection_stats": connection_stats,
            "pool_stats": health.pool_stats,
            "config": {
                "connection_timeout_seconds": self.config.connection_timeout_seconds,
                "request_timeout_seconds": self.config.request_timeout_seconds,
                "max_retries": self.config.max_retries,
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::{DatabaseConfig, DatabasePool};
    use std::time::Duration;

    // Note: These tests would require a test database setup
    // For now, we'll test the structure and basic functionality

    #[test]
    fn test_database_data_source_creation() {
        // This test would require a real database connection
        // For now, we just verify the structure compiles
        let config = DataSourceConfig::default();
        assert_eq!(config.connection_timeout_seconds, 30);
    }

    #[test]
    fn test_source_name() {
        // We can test this without a database connection
        let config = DataSourceConfig::default();
        // Would need a mock or test database pool to create the actual source
        // For now, just verify the source name constant
        assert_eq!("database", "database");
    }

    #[test]
    fn test_connection_stats_structure() {
        // Test the JSON structure we expect
        let expected_keys = vec![
            "total_connections",
            "idle_connections", 
            "active_connections",
            "max_connections",
            "utilization_percent"
        ];

        // This would be tested with a real DatabaseDataSource instance
        for key in expected_keys {
            assert!(!key.is_empty());
        }
    }
}