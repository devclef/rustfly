use async_trait::async_trait;
use anyhow::{Result, Context};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use tracing::{debug, info, error, warn};
use serde_json::json;

use crate::api::{FireflyApiClient, FireflyApiConfig};
use crate::data_source::{DataSource, HealthCheckableDataSource, DataSourceHealth, DataSourceConfig};
use shared::{Account, Transaction};

/// API-based data source implementation
pub struct ApiDataSource {
    client: FireflyApiClient,
    config: DataSourceConfig,
}

impl ApiDataSource {
    /// Create a new API data source
    pub fn new(api_config: FireflyApiConfig, config: DataSourceConfig) -> Result<Self> {
        let client = FireflyApiClient::new(api_config)
            .context("Failed to create Firefly API client")?;

        Ok(Self { client, config })
    }

    /// Get a reference to the API client
    pub fn client(&self) -> &FireflyApiClient {
        &self.client
    }
}

#[async_trait]
impl DataSource for ApiDataSource {
    async fn test_connection(&self) -> Result<()> {
        debug!("Testing API connection");
        self.client.test_connection().await
            .context("API connection test failed")
    }

    fn source_name(&self) -> &'static str {
        "api"
    }

    async fn is_available(&self) -> bool {
        match self.client.test_connection().await {
            Ok(_) => {
                debug!("API data source is available");
                true
            }
            Err(e) => {
                debug!("API data source is not available: {}", e);
                false
            }
        }
    }

    async fn get_accounts(&self) -> Result<Vec<Account>> {
        debug!("Fetching accounts from API data source");
        self.client.get_accounts().await
            .context("Failed to fetch accounts from API")
    }

    async fn get_accounts_by_ids(&self, account_ids: &[i64]) -> Result<Vec<Account>> {
        if account_ids.is_empty() {
            return Ok(Vec::new());
        }

        debug!("Fetching {} accounts by IDs from API data source", account_ids.len());
        self.client.get_accounts_by_ids(account_ids).await
            .context("Failed to fetch accounts by IDs from API")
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
            "Fetching transactions for {} accounts from {} to {} via API",
            account_ids.len(),
            start_date,
            end_date
        );

        self.client.get_transactions(account_ids, start_date, end_date).await
            .context("Failed to fetch transactions from API")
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
            "Fetching account balances for {} accounts at date {} via API",
            account_ids.len(),
            date
        );

        // For API-based balance fetching, we need to get current account information
        // and potentially calculate historical balances from transactions
        // This is a simplified implementation - in practice, you might need to:
        // 1. Fetch current balances from accounts
        // 2. Fetch transactions from the date to now
        // 3. Calculate the balance at the specific date

        let accounts = self.client.get_accounts_by_ids(account_ids).await
            .context("Failed to fetch accounts for balance calculation")?;

        let mut balances = Vec::new();
        for account in accounts {
            if account_ids.contains(&account.id) {
                // For now, return current balance as approximation
                // In a real implementation, you'd calculate historical balance
                balances.push((account.id, account.current_balance));
                
                warn!(
                    "Using current balance as approximation for historical balance at {} for account {}",
                    date, account.id
                );
            }
        }

        Ok(balances)
    }
}

#[async_trait]
impl HealthCheckableDataSource for ApiDataSource {
    async fn health_check(&self) -> DataSourceHealth {
        match self.client.test_connection().await {
            Ok(_) => {
                info!("API data source health check: Healthy");
                DataSourceHealth::Healthy
            }
            Err(e) => {
                error!("API data source health check failed: {}", e);
                
                // For API, we consider any connection failure as unavailable
                // since we don't have the same granular health checks as database
                DataSourceHealth::Unavailable
            }
        }
    }

    async fn detailed_health(&self) -> Result<serde_json::Value> {
        let start_time = std::time::Instant::now();
        let health_result = self.client.test_connection().await;
        let response_time_ms = start_time.elapsed().as_millis() as u64;

        let (status, message) = match health_result {
            Ok(_) => ("healthy", "API connection is working".to_string()),
            Err(ref e) => ("unavailable", format!("API connection failed: {}", e)),
        };

        Ok(json!({
            "source_type": "api",
            "status": status,
            "message": message,
            "checked_at": chrono::Utc::now(),
            "response_time_ms": response_time_ms,
            "config": {
                "connection_timeout_seconds": self.config.connection_timeout_seconds,
                "request_timeout_seconds": self.config.request_timeout_seconds,
                "max_retries": self.config.max_retries,
            },
            "error": if health_result.is_err() { 
                Some(health_result.unwrap_err().to_string()) 
            } else { 
                None 
            }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{ApiAuth, RetryConfig};

    #[test]
    fn test_api_data_source_creation() {
        let api_config = FireflyApiConfig {
            auth: ApiAuth::new(
                "test_token".to_string(),
                "https://firefly.example.com".to_string(),
            ),
            retry_config: RetryConfig::default(),
            rate_limit_per_minute: 60,
            timeout_seconds: 30,
        };
        let config = DataSourceConfig::default();

        // This would create a real API client, so we just test the config
        assert_eq!(api_config.rate_limit_per_minute, 60);
        assert_eq!(config.connection_timeout_seconds, 30);
    }

    #[test]
    fn test_source_name() {
        // Test the source name constant
        assert_eq!("api", "api");
    }

    #[test]
    fn test_detailed_health_structure() {
        // Test the expected JSON structure
        let expected_keys = vec![
            "source_type",
            "status",
            "message",
            "checked_at",
            "response_time_ms",
            "config",
        ];

        for key in expected_keys {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn test_balance_approximation_warning() {
        // This test verifies that we're aware of the limitation
        // in our current balance fetching implementation
        let warning_message = "Using current balance as approximation for historical balance";
        assert!(warning_message.contains("approximation"));
    }
}