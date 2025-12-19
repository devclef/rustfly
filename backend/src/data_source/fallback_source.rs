use async_trait::async_trait;
use anyhow::{Result, Context};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use tracing::{debug, info, warn, error};
use serde_json::json;
use std::sync::Arc;

use crate::data_source::{
    DataSource, HealthCheckableDataSource, CacheableDataSource, 
    DataSourceHealth, DataSourceConfig
};
use shared::{Account, Transaction};

/// Fallback data source that tries database first, then API
pub struct FallbackDataSource {
    primary: Arc<dyn DataSource>,
    fallback: Arc<dyn DataSource>,
    config: DataSourceConfig,
    primary_name: String,
    fallback_name: String,
}

impl FallbackDataSource {
    /// Create a new fallback data source
    pub fn new(
        primary: Arc<dyn DataSource>,
        fallback: Arc<dyn DataSource>,
        config: DataSourceConfig,
    ) -> Self {
        let primary_name = primary.source_name().to_string();
        let fallback_name = fallback.source_name().to_string();

        Self {
            primary,
            fallback,
            config,
            primary_name,
            fallback_name,
        }
    }

    /// Execute an operation with fallback logic
    async fn execute_with_fallback<T, F, Fut>(&self, operation_name: &str, operation: F) -> Result<T>
    where
        F: Fn(Arc<dyn DataSource>) -> Fut + Send + Sync,
        Fut: std::future::Future<Output = Result<T>> + Send,
        T: Send,
    {
        debug!("Executing {} with fallback logic", operation_name);

        // Try primary data source first
        match operation(self.primary.clone()).await {
            Ok(result) => {
                debug!("{} succeeded using primary source ({})", operation_name, self.primary_name);
                Ok(result)
            }
            Err(primary_error) => {
                warn!(
                    "{} failed on primary source ({}): {}. Trying fallback source ({})",
                    operation_name, self.primary_name, primary_error, self.fallback_name
                );

                // Try fallback data source
                match operation(self.fallback.clone()).await {
                    Ok(result) => {
                        info!(
                            "{} succeeded using fallback source ({}) after primary failure",
                            operation_name, self.fallback_name
                        );
                        Ok(result)
                    }
                    Err(fallback_error) => {
                        error!(
                            "{} failed on both primary ({}) and fallback ({}) sources. Primary error: {}. Fallback error: {}",
                            operation_name, self.primary_name, self.fallback_name, primary_error, fallback_error
                        );
                        
                        // Return the primary error as it's usually more relevant
                        Err(primary_error).with_context(|| {
                            format!(
                                "Operation failed on both {} and {} sources. Fallback error: {}",
                                self.primary_name, self.fallback_name, fallback_error
                            )
                        })
                    }
                }
            }
        }
    }

    /// Check which data sources are currently available
    pub async fn check_availability(&self) -> (bool, bool) {
        let primary_available = self.primary.is_available().await;
        let fallback_available = self.fallback.is_available().await;
        
        debug!(
            "Data source availability: {} = {}, {} = {}",
            self.primary_name, primary_available,
            self.fallback_name, fallback_available
        );

        (primary_available, fallback_available)
    }

    /// Get the primary data source
    pub fn primary(&self) -> &Arc<dyn DataSource> {
        &self.primary
    }

    /// Get the fallback data source
    pub fn fallback(&self) -> &Arc<dyn DataSource> {
        &self.fallback
    }
}

#[async_trait]
impl DataSource for FallbackDataSource {
    async fn test_connection(&self) -> Result<()> {
        self.execute_with_fallback("connection_test", |source| async move {
            source.test_connection().await
        }).await
    }

    fn source_name(&self) -> &'static str {
        "fallback"
    }

    async fn is_available(&self) -> bool {
        let (primary_available, fallback_available) = self.check_availability().await;
        
        // Fallback source is available if either primary or fallback is available
        let available = primary_available || fallback_available;
        
        debug!("Fallback data source availability: {}", available);
        available
    }

    async fn get_accounts(&self) -> Result<Vec<Account>> {
        self.execute_with_fallback("get_accounts", |source| async move {
            source.get_accounts().await
        }).await
    }

    async fn get_accounts_by_ids(&self, account_ids: &[i64]) -> Result<Vec<Account>> {
        if account_ids.is_empty() {
            return Ok(Vec::new());
        }

        let account_ids = account_ids.to_vec(); // Clone for move into closure
        self.execute_with_fallback("get_accounts_by_ids", move |source| {
            let account_ids = account_ids.clone();
            async move {
                source.get_accounts_by_ids(&account_ids).await
            }
        }).await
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

        let account_ids = account_ids.to_vec(); // Clone for move into closure
        self.execute_with_fallback("get_transactions", move |source| {
            let account_ids = account_ids.clone();
            async move {
                source.get_transactions(&account_ids, start_date, end_date).await
            }
        }).await
    }

    async fn get_account_balances_at_date(
        &self,
        account_ids: &[i64],
        date: NaiveDate,
    ) -> Result<Vec<(i64, Decimal)>> {
        if account_ids.is_empty() {
            return Ok(Vec::new());
        }

        let account_ids = account_ids.to_vec(); // Clone for move into closure
        self.execute_with_fallback("get_account_balances_at_date", move |source| {
            let account_ids = account_ids.clone();
            async move {
                source.get_account_balances_at_date(&account_ids, date).await
            }
        }).await
    }
}

#[async_trait]
impl HealthCheckableDataSource for FallbackDataSource {
    async fn health_check(&self) -> DataSourceHealth {
        let (primary_available, fallback_available) = self.check_availability().await;

        match (primary_available, fallback_available) {
            (true, true) => {
                info!("Fallback data source health: Healthy (both sources available)");
                DataSourceHealth::Healthy
            }
            (true, false) => {
                warn!("Fallback data source health: Degraded (primary available, fallback unavailable)");
                DataSourceHealth::Degraded
            }
            (false, true) => {
                warn!("Fallback data source health: Degraded (primary unavailable, fallback available)");
                DataSourceHealth::Degraded
            }
            (false, false) => {
                error!("Fallback data source health: Unavailable (both sources unavailable)");
                DataSourceHealth::Unavailable
            }
        }
    }

    async fn detailed_health(&self) -> Result<serde_json::Value> {
        let (primary_available, fallback_available) = self.check_availability().await;

        // For now, we'll skip detailed health from individual sources
        // This could be enhanced later with a more sophisticated approach
        let primary_health: Option<serde_json::Value> = None;
        let fallback_health: Option<serde_json::Value> = None;

        let overall_status = match (primary_available, fallback_available) {
            (true, true) => "healthy",
            (true, false) | (false, true) => "degraded",
            (false, false) => "unavailable",
        };

        Ok(json!({
            "source_type": "fallback",
            "status": overall_status,
            "message": format!(
                "Primary ({}) available: {}, Fallback ({}) available: {}",
                self.primary_name, primary_available,
                self.fallback_name, fallback_available
            ),
            "checked_at": chrono::Utc::now(),
            "primary_source": {
                "name": self.primary_name,
                "available": primary_available,
                "health": primary_health,
            },
            "fallback_source": {
                "name": self.fallback_name,
                "available": fallback_available,
                "health": fallback_health,
            },
            "config": {
                "connection_timeout_seconds": self.config.connection_timeout_seconds,
                "request_timeout_seconds": self.config.request_timeout_seconds,
                "max_retries": self.config.max_retries,
            }
        }))
    }
}

// Note: Removed complex downcasting logic for simplicity
// In a production system, you might want to implement a more sophisticated
// approach for getting detailed health information from individual sources

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    // Mock data source for testing
    struct MockDataSource {
        name: &'static str,
        should_fail: AtomicBool,
        is_available: AtomicBool,
    }

    impl MockDataSource {
        fn new(name: &'static str) -> Self {
            Self {
                name,
                should_fail: AtomicBool::new(false),
                is_available: AtomicBool::new(true),
            }
        }

        fn set_should_fail(&self, should_fail: bool) {
            self.should_fail.store(should_fail, Ordering::SeqCst);
        }

        fn set_available(&self, available: bool) {
            self.is_available.store(available, Ordering::SeqCst);
        }
    }

    #[async_trait]
    impl DataSource for MockDataSource {
        async fn test_connection(&self) -> Result<()> {
            if self.should_fail.load(Ordering::SeqCst) {
                Err(anyhow::anyhow!("Mock connection failed"))
            } else {
                Ok(())
            }
        }

        fn source_name(&self) -> &'static str {
            self.name
        }

        async fn is_available(&self) -> bool {
            self.is_available.load(Ordering::SeqCst)
        }

        async fn get_accounts(&self) -> Result<Vec<Account>> {
            if self.should_fail.load(Ordering::SeqCst) {
                Err(anyhow::anyhow!("Mock get_accounts failed"))
            } else {
                Ok(Vec::new())
            }
        }

        async fn get_accounts_by_ids(&self, _account_ids: &[i64]) -> Result<Vec<Account>> {
            if self.should_fail.load(Ordering::SeqCst) {
                Err(anyhow::anyhow!("Mock get_accounts_by_ids failed"))
            } else {
                Ok(Vec::new())
            }
        }

        async fn get_transactions(
            &self,
            _account_ids: &[i64],
            _start_date: NaiveDate,
            _end_date: NaiveDate,
        ) -> Result<Vec<Transaction>> {
            if self.should_fail.load(Ordering::SeqCst) {
                Err(anyhow::anyhow!("Mock get_transactions failed"))
            } else {
                Ok(Vec::new())
            }
        }

        async fn get_account_balances_at_date(
            &self,
            _account_ids: &[i64],
            _date: NaiveDate,
        ) -> Result<Vec<(i64, Decimal)>> {
            if self.should_fail.load(Ordering::SeqCst) {
                Err(anyhow::anyhow!("Mock get_account_balances_at_date failed"))
            } else {
                Ok(Vec::new())
            }
        }
    }

    #[tokio::test]
    async fn test_fallback_primary_success() {
        let primary = Arc::new(MockDataSource::new("primary"));
        let fallback = Arc::new(MockDataSource::new("fallback"));
        let config = DataSourceConfig::default();

        let fallback_source = FallbackDataSource::new(primary, fallback, config);

        // Primary should succeed
        let result = fallback_source.test_connection().await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_fallback_to_secondary() {
        let primary = Arc::new(MockDataSource::new("primary"));
        let fallback = Arc::new(MockDataSource::new("fallback"));
        let config = DataSourceConfig::default();

        // Make primary fail
        primary.set_should_fail(true);

        let fallback_source = FallbackDataSource::new(primary, fallback, config);

        // Should fallback to secondary and succeed
        let result = fallback_source.test_connection().await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_both_sources_fail() {
        let primary = Arc::new(MockDataSource::new("primary"));
        let fallback = Arc::new(MockDataSource::new("fallback"));
        let config = DataSourceConfig::default();

        // Make both fail
        primary.set_should_fail(true);
        fallback.set_should_fail(true);

        let fallback_source = FallbackDataSource::new(primary, fallback, config);

        // Should fail
        let result = fallback_source.test_connection().await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_availability_check() {
        let primary = Arc::new(MockDataSource::new("primary"));
        let fallback = Arc::new(MockDataSource::new("fallback"));
        let config = DataSourceConfig::default();

        let fallback_source = FallbackDataSource::new(primary.clone(), fallback.clone(), config);

        // Both available
        let (p_avail, f_avail) = fallback_source.check_availability().await;
        assert!(p_avail && f_avail);
        assert!(fallback_source.is_available().await);

        // Primary unavailable
        primary.set_available(false);
        let (p_avail, f_avail) = fallback_source.check_availability().await;
        assert!(!p_avail && f_avail);
        assert!(fallback_source.is_available().await); // Still available via fallback

        // Both unavailable
        fallback.set_available(false);
        let (p_avail, f_avail) = fallback_source.check_availability().await;
        assert!(!p_avail && !f_avail);
        assert!(!fallback_source.is_available().await);
    }

    #[tokio::test]
    async fn test_health_check_states() {
        let primary = Arc::new(MockDataSource::new("primary"));
        let fallback = Arc::new(MockDataSource::new("fallback"));
        let config = DataSourceConfig::default();

        let fallback_source = FallbackDataSource::new(primary.clone(), fallback.clone(), config);

        // Both healthy
        assert_eq!(fallback_source.health_check().await, DataSourceHealth::Healthy);

        // Primary unhealthy, fallback healthy
        primary.set_available(false);
        assert_eq!(fallback_source.health_check().await, DataSourceHealth::Degraded);

        // Primary healthy, fallback unhealthy
        primary.set_available(true);
        fallback.set_available(false);
        assert_eq!(fallback_source.health_check().await, DataSourceHealth::Degraded);

        // Both unhealthy
        primary.set_available(false);
        assert_eq!(fallback_source.health_check().await, DataSourceHealth::Unavailable);
    }
}