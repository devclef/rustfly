use async_trait::async_trait;
use anyhow::Result;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use shared::{Account, Transaction};

/// Trait defining the interface for data sources
#[async_trait]
pub trait DataSource: Send + Sync {
    /// Test the connection to the data source
    async fn test_connection(&self) -> Result<()>;

    /// Get the name/type of this data source for logging
    fn source_name(&self) -> &'static str;

    /// Check if this data source is currently available
    async fn is_available(&self) -> bool;

    /// Fetch all accounts
    async fn get_accounts(&self) -> Result<Vec<Account>>;

    /// Fetch accounts by their IDs
    async fn get_accounts_by_ids(&self, account_ids: &[i64]) -> Result<Vec<Account>>;

    /// Fetch transactions for specific accounts within a date range
    async fn get_transactions(
        &self,
        account_ids: &[i64],
        start_date: NaiveDate,
        end_date: NaiveDate,
    ) -> Result<Vec<Transaction>>;

    /// Get account balances at a specific date
    /// Returns a vector of (account_id, balance) tuples
    async fn get_account_balances_at_date(
        &self,
        account_ids: &[i64],
        date: NaiveDate,
    ) -> Result<Vec<(i64, Decimal)>>;
}

#[async_trait]
impl DataSource for std::sync::Arc<dyn DataSource> {
    async fn test_connection(&self) -> Result<()> {
        (**self).test_connection().await
    }

    fn source_name(&self) -> &'static str {
        (**self).source_name()
    }

    async fn is_available(&self) -> bool {
        (**self).is_available().await
    }

    async fn get_accounts(&self) -> Result<Vec<Account>> {
        (**self).get_accounts().await
    }

    async fn get_accounts_by_ids(&self, account_ids: &[i64]) -> Result<Vec<Account>> {
        (**self).get_accounts_by_ids(account_ids).await
    }

    async fn get_transactions(
        &self,
        account_ids: &[i64],
        start_date: NaiveDate,
        end_date: NaiveDate,
    ) -> Result<Vec<Transaction>> {
        (**self).get_transactions(account_ids, start_date, end_date).await
    }

    async fn get_account_balances_at_date(
        &self,
        account_ids: &[i64],
        date: NaiveDate,
    ) -> Result<Vec<(i64, Decimal)>> {
        (**self).get_account_balances_at_date(account_ids, date).await
    }
}

/// Health status of a data source
#[derive(Debug, Clone, PartialEq)]
pub enum DataSourceHealth {
    Healthy,
    Degraded,
    Unavailable,
}

/// Extended trait for data sources that support health monitoring
#[async_trait]
pub trait HealthCheckableDataSource: DataSource {
    /// Perform a health check on the data source
    async fn health_check(&self) -> DataSourceHealth;

    /// Get detailed health information
    async fn detailed_health(&self) -> Result<serde_json::Value>;
}

/// Trait for data sources that support caching
#[async_trait]
pub trait CacheableDataSource: DataSource {
    /// Clear all cached data
    async fn clear_cache(&self) -> Result<()>;

    /// Clear cached data for specific accounts
    async fn clear_cache_for_accounts(&self, account_ids: &[i64]) -> Result<()>;

    /// Get cache statistics
    async fn cache_stats(&self) -> Result<serde_json::Value>;
}

/// Configuration for data source behavior
#[derive(Debug, Clone)]
pub struct DataSourceConfig {
    pub connection_timeout_seconds: u64,
    pub request_timeout_seconds: u64,
    pub max_retries: u32,
    pub enable_caching: bool,
    pub cache_ttl_seconds: u64,
}

impl Default for DataSourceConfig {
    fn default() -> Self {
        Self {
            connection_timeout_seconds: 30,
            request_timeout_seconds: 60,
            max_retries: 3,
            enable_caching: true,
            cache_ttl_seconds: 300, // 5 minutes
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_data_source_config_default() {
        let config = DataSourceConfig::default();
        assert_eq!(config.connection_timeout_seconds, 30);
        assert_eq!(config.request_timeout_seconds, 60);
        assert_eq!(config.max_retries, 3);
        assert!(config.enable_caching);
        assert_eq!(config.cache_ttl_seconds, 300);
    }

    #[test]
    fn test_data_source_health_equality() {
        assert_eq!(DataSourceHealth::Healthy, DataSourceHealth::Healthy);
        assert_eq!(DataSourceHealth::Degraded, DataSourceHealth::Degraded);
        assert_eq!(DataSourceHealth::Unavailable, DataSourceHealth::Unavailable);

        assert_ne!(DataSourceHealth::Healthy, DataSourceHealth::Degraded);
        assert_ne!(DataSourceHealth::Degraded, DataSourceHealth::Unavailable);
    }
}
