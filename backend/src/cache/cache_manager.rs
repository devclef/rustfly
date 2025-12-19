use anyhow::{Context, Result};
use async_trait::async_trait;

use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use tracing::{debug, info, warn};

use crate::cache::{CacheKey, RedisCache, RedisCacheConfig, CacheStats};

/// Trait for cache operations
#[async_trait]
pub trait CacheProvider: Send + Sync {
    /// Get a JSON string from cache
    async fn get_json(&self, key: &CacheKey) -> Result<Option<String>>;

    /// Set a JSON string in cache with default TTL
    async fn set_json(&self, key: &CacheKey, value: &str) -> Result<()>;

    /// Set a JSON string in cache with custom TTL
    async fn set_json_with_ttl(&self, key: &CacheKey, value: &str, ttl: Duration) -> Result<()>;

    /// Delete a specific key
    async fn delete(&self, key: &CacheKey) -> Result<bool>;

    /// Delete keys matching a pattern
    async fn delete_pattern(&self, pattern: &str) -> Result<u32>;

    /// Invalidate cache entries for specific accounts
    async fn invalidate_accounts(&self, account_ids: &[i64]) -> Result<u32>;

    /// Clear all cache entries
    async fn clear_all(&self) -> Result<()>;

    /// Get cache statistics
    async fn get_stats(&self) -> Result<CacheStats>;

    /// Test cache connection
    async fn test_connection(&self) -> Result<()>;
}

/// Cache manager that handles different cache strategies
pub struct CacheManager {
    provider: Arc<dyn CacheProvider>,
    config: CacheManagerConfig,
}

/// Configuration for cache manager
#[derive(Debug, Clone)]
pub struct CacheManagerConfig {
    pub enable_cache: bool,
    pub default_ttl: Duration,
    pub account_data_ttl: Duration,
    pub transaction_data_ttl: Duration,
    pub health_check_ttl: Duration,
    pub enable_cache_warming: bool,
}

impl Default for CacheManagerConfig {
    fn default() -> Self {
        Self {
            enable_cache: true,
            default_ttl: Duration::from_secs(300), // 5 minutes
            account_data_ttl: Duration::from_secs(600), // 10 minutes (accounts change less frequently)
            transaction_data_ttl: Duration::from_secs(180), // 3 minutes (transactions are more dynamic)
            health_check_ttl: Duration::from_secs(60), // 1 minute
            enable_cache_warming: true,
        }
    }
}

impl CacheManager {
    /// Create a new cache manager with Redis provider
    pub fn new_with_redis(redis_config: RedisCacheConfig, manager_config: CacheManagerConfig) -> Result<Self> {
        let redis_cache = RedisCache::new(redis_config)?;
        let provider = Arc::new(redis_cache);

        Ok(Self {
            provider,
            config: manager_config,
        })
    }

    /// Create a cache manager with a custom provider
    pub fn new_with_provider(provider: Arc<dyn CacheProvider>, config: CacheManagerConfig) -> Self {
        Self {
            provider,
            config,
        }
    }

    /// Get appropriate TTL for a cache key type
    fn get_ttl_for_key(&self, key: &CacheKey) -> Duration {
        match key {
            CacheKey::AllAccounts | CacheKey::AccountsByIds(_) => self.config.account_data_ttl,
            CacheKey::Transactions { .. } | CacheKey::AccountBalances { .. } => self.config.transaction_data_ttl,
            CacheKey::NetWorth { .. } => self.config.transaction_data_ttl, // Net worth depends on transactions
            CacheKey::HealthCheck(_) => self.config.health_check_ttl,
        }
    }

    /// Get a value from cache if caching is enabled
    pub async fn get<T>(&self, key: &CacheKey) -> Result<Option<T>>
    where
        T: for<'de> Deserialize<'de> + Send,
    {
        if !self.config.enable_cache {
            debug!("Cache disabled, returning None for key: {}", key);
            return Ok(None);
        }

        match self.provider.get_json(key).await? {
            Some(json_str) => {
                let value: T = serde_json::from_str(&json_str)?;
                Ok(Some(value))
            }
            None => Ok(None),
        }
    }

    /// Set a value in cache if caching is enabled
    pub async fn set<T>(&self, key: &CacheKey, value: &T) -> Result<()>
    where
        T: Serialize + Send + Sync,
    {
        if !self.config.enable_cache {
            debug!("Cache disabled, skipping set for key: {}", key);
            return Ok(());
        }

        let json_str = serde_json::to_string(value)?;
        let ttl = self.get_ttl_for_key(key);
        self.provider.set_json_with_ttl(key, &json_str, ttl).await
    }

    /// Set a value in cache with custom TTL
    pub async fn set_with_ttl<T>(&self, key: &CacheKey, value: &T, ttl: Duration) -> Result<()>
    where
        T: Serialize + Send + Sync,
    {
        if !self.config.enable_cache {
            debug!("Cache disabled, skipping set for key: {}", key);
            return Ok(());
        }

        let json_str = serde_json::to_string(value)?;
        self.provider.set_json_with_ttl(key, &json_str, ttl).await
    }

    /// Delete a specific key
    pub async fn delete(&self, key: &CacheKey) -> Result<bool> {
        if !self.config.enable_cache {
            debug!("Cache disabled, skipping delete for key: {}", key);
            return Ok(false);
        }

        self.provider.delete(key).await
    }

    /// Invalidate cache entries for specific accounts
    pub async fn invalidate_accounts(&self, account_ids: &[i64]) -> Result<u32> {
        if !self.config.enable_cache {
            debug!("Cache disabled, skipping account invalidation for: {:?}", account_ids);
            return Ok(0);
        }

        info!("Invalidating cache for accounts: {:?}", account_ids);
        self.provider.invalidate_accounts(account_ids).await
    }

    /// Clear all cache entries
    pub async fn clear_all(&self) -> Result<()> {
        if !self.config.enable_cache {
            debug!("Cache disabled, skipping clear all");
            return Ok(());
        }

        info!("Clearing all cache entries");
        self.provider.clear_all().await
    }

    /// Get cache statistics
    pub async fn get_stats(&self) -> Result<CacheStats> {
        self.provider.get_stats().await
    }

    /// Test cache connection
    pub async fn test_connection(&self) -> Result<()> {
        self.provider.test_connection().await
    }

    /// Check if caching is enabled
    pub fn is_enabled(&self) -> bool {
        self.config.enable_cache
    }

    /// Get cache configuration
    pub fn config(&self) -> &CacheManagerConfig {
        &self.config
    }

    /// Warm up cache with frequently accessed data
    pub async fn warm_cache(&self, warm_data: CacheWarmupData) -> Result<()> {
        if !self.config.enable_cache || !self.config.enable_cache_warming {
            debug!("Cache warming disabled");
            return Ok(());
        }

        info!("Starting cache warmup");

        // Warm up account data
        if let Some(accounts) = warm_data.accounts {
            let key = CacheKey::AllAccounts;
            if let Err(e) = self.set(&key, &accounts).await {
                warn!("Failed to warm up accounts cache: {}", e);
            } else {
                debug!("Warmed up accounts cache with {} accounts", accounts.len());
            }
        }

        // Warm up frequently accessed account balances
        for (account_ids, date, balances) in warm_data.account_balances {
            let key = CacheKey::AccountBalances { account_ids, date };
            if let Err(e) = self.set(&key, &balances).await {
                warn!("Failed to warm up account balances cache: {}", e);
            } else {
                debug!("Warmed up account balances cache for date: {}", date);
            }
        }

        info!("Cache warmup completed");
        Ok(())
    }
}

/// Data structure for cache warmup
#[derive(Debug, Default)]
pub struct CacheWarmupData {
    pub accounts: Option<Vec<shared::Account>>,
    pub account_balances: Vec<(Vec<i64>, chrono::NaiveDate, Vec<(i64, rust_decimal::Decimal)>)>,
}



#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    /// Mock cache provider for testing
    struct MockCacheProvider {
        data: Mutex<HashMap<String, String>>,
        stats: Mutex<CacheStats>,
    }

    impl MockCacheProvider {
        fn new() -> Self {
            Self {
                data: Mutex::new(HashMap::new()),
                stats: Mutex::new(CacheStats::default()),
            }
        }
    }

    #[async_trait]
    impl CacheProvider for MockCacheProvider {
        async fn get_json(&self, key: &CacheKey) -> Result<Option<String>> {
            let data = self.data.lock().unwrap();
            let key_str = key.to_string();
            
            if let Some(json_str) = data.get(&key_str) {
                let mut stats = self.stats.lock().unwrap();
                stats.hits += 1;
                Ok(Some(json_str.clone()))
            } else {
                let mut stats = self.stats.lock().unwrap();
                stats.misses += 1;
                Ok(None)
            }
        }

        async fn set_json(&self, key: &CacheKey, value: &str) -> Result<()> {
            let mut data = self.data.lock().unwrap();
            let key_str = key.to_string();
            data.insert(key_str, value.to_string());
            Ok(())
        }

        async fn set_json_with_ttl(&self, key: &CacheKey, value: &str, _ttl: Duration) -> Result<()> {
            self.set_json(key, value).await
        }

        async fn delete(&self, key: &CacheKey) -> Result<bool> {
            let mut data = self.data.lock().unwrap();
            let key_str = key.to_string();
            Ok(data.remove(&key_str).is_some())
        }

        async fn delete_pattern(&self, _pattern: &str) -> Result<u32> {
            Ok(0) // Simplified for mock
        }

        async fn invalidate_accounts(&self, _account_ids: &[i64]) -> Result<u32> {
            Ok(0) // Simplified for mock
        }

        async fn clear_all(&self) -> Result<()> {
            let mut data = self.data.lock().unwrap();
            data.clear();
            Ok(())
        }

        async fn get_stats(&self) -> Result<CacheStats> {
            let stats = self.stats.lock().unwrap();
            Ok(stats.clone())
        }

        async fn test_connection(&self) -> Result<()> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn test_cache_manager_basic_operations() {
        let mock_provider = Arc::new(MockCacheProvider::new());
        let config = CacheManagerConfig::default();
        let cache_manager = CacheManager::new_with_provider(mock_provider, config);

        let key = CacheKey::AllAccounts;
        let test_data = vec![1, 2, 3];

        // Test set and get
        cache_manager.set(&key, &test_data).await.unwrap();
        let retrieved: Option<Vec<i32>> = cache_manager.get(&key).await.unwrap();
        assert_eq!(retrieved, Some(test_data));

        // Test delete
        let deleted = cache_manager.delete(&key).await.unwrap();
        assert!(deleted);

        // Verify deletion
        let retrieved_after_delete: Option<Vec<i32>> = cache_manager.get(&key).await.unwrap();
        assert_eq!(retrieved_after_delete, None);
    }

    #[tokio::test]
    async fn test_cache_manager_disabled() {
        let mock_provider = Arc::new(MockCacheProvider::new());
        let mut config = CacheManagerConfig::default();
        config.enable_cache = false;
        let cache_manager = CacheManager::new_with_provider(mock_provider, config);

        let key = CacheKey::AllAccounts;
        let test_data = vec![1, 2, 3];

        // Operations should succeed but not actually cache
        cache_manager.set(&key, &test_data).await.unwrap();
        let retrieved: Option<Vec<i32>> = cache_manager.get(&key).await.unwrap();
        assert_eq!(retrieved, None); // Should be None because caching is disabled
    }

    #[test]
    fn test_cache_manager_config_default() {
        let config = CacheManagerConfig::default();
        assert!(config.enable_cache);
        assert_eq!(config.default_ttl, Duration::from_secs(300));
        assert_eq!(config.account_data_ttl, Duration::from_secs(600));
        assert_eq!(config.transaction_data_ttl, Duration::from_secs(180));
        assert_eq!(config.health_check_ttl, Duration::from_secs(60));
        assert!(config.enable_cache_warming);
    }
}