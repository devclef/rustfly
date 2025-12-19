use anyhow::{Context, Result};
use redis::{Client, AsyncCommands};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::sync::Mutex;
use tracing::{debug, info, warn};

use crate::cache::CacheKey;

/// Configuration for Redis cache
#[derive(Debug, Clone)]
pub struct RedisCacheConfig {
    pub url: String,
    pub connection_timeout: Duration,
    pub default_ttl: Duration,
    pub max_connections: u32,
    pub enable_compression: bool,
}

impl Default for RedisCacheConfig {
    fn default() -> Self {
        Self {
            url: "redis://localhost:6379".to_string(),
            connection_timeout: Duration::from_secs(5),
            default_ttl: Duration::from_secs(300), // 5 minutes
            max_connections: 10,
            enable_compression: false,
        }
    }
}

/// Redis-based cache implementation
pub struct RedisCache {
    client: Client,
    config: RedisCacheConfig,
}

impl RedisCache {
    /// Create a new Redis cache instance
    pub fn new(config: RedisCacheConfig) -> Result<Self> {
        let client = Client::open(config.url.as_str())
            .context("Failed to create Redis client")?;

        Ok(Self {
            client,
            config,
        })
    }

    /// Get a Redis connection
    async fn get_connection(&self) -> Result<redis::aio::Connection> {
        info!("Creating new Redis connection to {}", self.config.url);
        let conn = self.client.get_async_connection().await
            .context("Failed to establish Redis connection")?;
        Ok(conn)
    }

    /// Test the Redis connection
    pub async fn test_connection(&self) -> Result<()> {
        let mut conn = self.get_connection().await?;
        let _: String = redis::cmd("PING").query_async(&mut conn).await
            .context("Redis ping failed")?;
        debug!("Redis connection test successful");
        Ok(())
    }

    /// Get a value from cache
    pub async fn get<T>(&self, key: &CacheKey) -> Result<Option<T>>
    where
        T: for<'de> Deserialize<'de>,
    {
        let mut conn = self.get_connection().await?;
        let key_str = key.to_string();
        
        debug!("Getting cache key: {}", key_str);
        
        let result: Option<String> = conn.get(&key_str).await
            .context("Failed to get value from Redis")?;

        match result {
            Some(json_str) => {
                let value: T = serde_json::from_str(&json_str)
                    .context("Failed to deserialize cached value")?;
                debug!("Cache hit for key: {}", key_str);
                Ok(Some(value))
            }
            None => {
                debug!("Cache miss for key: {}", key_str);
                Ok(None)
            }
        }
    }

    /// Set a value in cache with default TTL
    pub async fn set<T>(&self, key: &CacheKey, value: &T) -> Result<()>
    where
        T: Serialize,
    {
        self.set_with_ttl(key, value, self.config.default_ttl).await
    }

    /// Set a value in cache with custom TTL
    pub async fn set_with_ttl<T>(&self, key: &CacheKey, value: &T, ttl: Duration) -> Result<()>
    where
        T: Serialize,
    {
        let mut conn = self.get_connection().await?;
        let key_str = key.to_string();
        let json_str = serde_json::to_string(value)
            .context("Failed to serialize value for caching")?;

        debug!("Setting cache key: {} with TTL: {:?}", key_str, ttl);

        let _: () = conn.set_ex(&key_str, &json_str, ttl.as_secs()).await
            .context("Failed to set value in Redis")?;

        debug!("Successfully cached key: {}", key_str);
        Ok(())
    }

    /// Delete a specific key from cache
    pub async fn delete(&self, key: &CacheKey) -> Result<bool> {
        let mut conn = self.get_connection().await?;
        let key_str = key.to_string();
        
        debug!("Deleting cache key: {}", key_str);
        
        let deleted: i32 = conn.del(&key_str).await
            .context("Failed to delete key from Redis")?;

        let was_deleted = deleted > 0;
        if was_deleted {
            debug!("Successfully deleted cache key: {}", key_str);
        } else {
            debug!("Cache key not found for deletion: {}", key_str);
        }
        
        Ok(was_deleted)
    }

    /// Delete multiple keys matching a pattern
    pub async fn delete_pattern(&self, pattern: &str) -> Result<u32> {
        let mut conn = self.get_connection().await?;
        
        debug!("Deleting cache keys matching pattern: {}", pattern);
        
        // Get all keys matching the pattern
        let keys: Vec<String> = redis::cmd("KEYS").arg(pattern).query_async(&mut conn).await
            .context("Failed to get keys matching pattern")?;

        if keys.is_empty() {
            debug!("No keys found matching pattern: {}", pattern);
            return Ok(0);
        }

        // Delete all matching keys
        let deleted: i32 = conn.del(&keys).await
            .context("Failed to delete keys matching pattern")?;

        let deleted_count = deleted as u32;
        debug!("Deleted {} keys matching pattern: {}", deleted_count, pattern);
        Ok(deleted_count)
    }

    /// Clear all cache entries for specific accounts
    pub async fn invalidate_accounts(&self, account_ids: &[i64]) -> Result<u32> {
        let patterns = CacheKey::account_invalidation_pattern(account_ids);
        let mut total_deleted = 0;

        for pattern in patterns {
            match self.delete_pattern(&pattern).await {
                Ok(deleted) => total_deleted += deleted,
                Err(e) => {
                    warn!("Failed to delete pattern {}: {}", pattern, e);
                }
            }
        }

        info!("Invalidated {} cache entries for accounts: {:?}", total_deleted, account_ids);
        Ok(total_deleted)
    }

    /// Clear all cache entries
    pub async fn clear_all(&self) -> Result<()> {
        let mut conn = self.get_connection().await?;
        
        info!("Clearing all cache entries");
        
        let _: () = redis::cmd("FLUSHDB").query_async(&mut conn).await
            .context("Failed to clear all cache entries")?;

        info!("Successfully cleared all cache entries");
        Ok(())
    }

    /// Get cache statistics
    pub async fn get_stats(&self) -> Result<CacheStats> {
        let mut conn = self.get_connection().await?;
        
        let info: String = redis::cmd("INFO").arg("stats").query_async(&mut conn).await
            .context("Failed to get Redis stats")?;

        // Parse basic stats from Redis INFO output
        let mut stats = CacheStats::default();
        
        for line in info.lines() {
            if let Some((key, value)) = line.split_once(':') {
                match key {
                    "keyspace_hits" => {
                        stats.hits = value.parse().unwrap_or(0);
                    }
                    "keyspace_misses" => {
                        stats.misses = value.parse().unwrap_or(0);
                    }
                    "used_memory" => {
                        stats.memory_usage_bytes = value.parse().unwrap_or(0);
                    }
                    _ => {}
                }
            }
        }

        // Get total number of keys
        let key_count: i32 = redis::cmd("DBSIZE").query_async(&mut conn).await
            .context("Failed to get database size")?;
        stats.total_keys = key_count as u64;

        Ok(stats)
    }

    /// Check if a key exists in cache
    pub async fn exists(&self, key: &CacheKey) -> Result<bool> {
        let mut conn = self.get_connection().await?;
        let key_str = key.to_string();
        
        let exists: bool = conn.exists(&key_str).await
            .context("Failed to check key existence")?;

        Ok(exists)
    }

    /// Get TTL for a key
    pub async fn get_ttl(&self, key: &CacheKey) -> Result<Option<Duration>> {
        let mut conn = self.get_connection().await?;
        let key_str = key.to_string();
        
        let ttl_seconds: i64 = conn.ttl(&key_str).await
            .context("Failed to get TTL")?;

        match ttl_seconds {
            -2 => Ok(None), // Key doesn't exist
            -1 => Ok(Some(Duration::MAX)), // Key exists but has no TTL
            seconds if seconds > 0 => Ok(Some(Duration::from_secs(seconds as u64))),
            _ => Ok(None),
        }
    }
}

/// Cache statistics
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct CacheStats {
    pub hits: u64,
    pub misses: u64,
    pub total_keys: u64,
    pub memory_usage_bytes: u64,
}

impl CacheStats {
    pub fn hit_rate(&self) -> f64 {
        if self.hits + self.misses == 0 {
            0.0
        } else {
            self.hits as f64 / (self.hits + self.misses) as f64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Serialize, Deserialize, PartialEq)]
    struct TestData {
        id: i64,
        name: String,
    }

    // Note: These tests require a running Redis instance
    // They are integration tests and should be run with `cargo test --ignored`

    #[tokio::test]
    #[ignore = "requires Redis instance"]
    async fn test_redis_cache_basic_operations() {
        let config = RedisCacheConfig::default();
        let cache = RedisCache::new(config).unwrap();

        // Test connection
        cache.test_connection().await.unwrap();

        // Test set and get
        let key = CacheKey::AllAccounts;
        let test_data = TestData {
            id: 1,
            name: "Test Account".to_string(),
        };

        // Set value
        cache.set(&key, &test_data).await.unwrap();

        // Get value
        let retrieved: Option<TestData> = cache.get(&key).await.unwrap();
        assert_eq!(retrieved, Some(test_data));

        // Test delete
        let deleted = cache.delete(&key).await.unwrap();
        assert!(deleted);

        // Verify deletion
        let retrieved_after_delete: Option<TestData> = cache.get(&key).await.unwrap();
        assert_eq!(retrieved_after_delete, None);
    }

    #[tokio::test]
    #[ignore = "requires Redis instance"]
    async fn test_redis_cache_ttl() {
        let config = RedisCacheConfig::default();
        let cache = RedisCache::new(config).unwrap();

        let key = CacheKey::AllAccounts;
        let test_data = TestData {
            id: 1,
            name: "Test Account".to_string(),
        };

        // Set with short TTL
        cache.set_with_ttl(&key, &test_data, Duration::from_secs(1)).await.unwrap();

        // Should exist immediately
        assert!(cache.exists(&key).await.unwrap());

        // Wait for expiration
        tokio::time::sleep(Duration::from_secs(2)).await;

        // Should not exist after TTL
        assert!(!cache.exists(&key).await.unwrap());
    }

    #[test]
    fn test_cache_stats_hit_rate() {
        let mut stats = CacheStats::default();
        assert_eq!(stats.hit_rate(), 0.0);

        stats.hits = 80;
        stats.misses = 20;
        assert_eq!(stats.hit_rate(), 0.8);

        stats.hits = 0;
        stats.misses = 100;
        assert_eq!(stats.hit_rate(), 0.0);
    }
}
use crate::cache::cache_manager::CacheProvider;
use async_trait::async_trait;

/// Implementation of CacheProvider for RedisCache
#[async_trait]
impl CacheProvider for RedisCache {
    async fn get_json(&self, key: &CacheKey) -> Result<Option<String>> {
        let mut conn = self.get_connection().await?;
        let key_str = key.to_string();
        
        debug!("Getting cache key: {}", key_str);
        
        let result: Option<String> = conn.get(&key_str).await
            .context("Failed to get value from Redis")?;

        match result {
            Some(json_str) => {
                debug!("Cache hit for key: {}", key_str);
                Ok(Some(json_str))
            }
            None => {
                debug!("Cache miss for key: {}", key_str);
                Ok(None)
            }
        }
    }

    async fn set_json(&self, key: &CacheKey, value: &str) -> Result<()> {
        self.set_json_with_ttl(key, value, self.config.default_ttl).await
    }

    async fn set_json_with_ttl(&self, key: &CacheKey, value: &str, ttl: Duration) -> Result<()> {
        let mut conn = self.get_connection().await?;
        let key_str = key.to_string();

        debug!("Setting cache key: {} with TTL: {:?}", key_str, ttl);

        let _: () = conn.set_ex(&key_str, value, ttl.as_secs()).await
            .context("Failed to set value in Redis")?;

        debug!("Successfully cached key: {}", key_str);
        Ok(())
    }

    async fn delete(&self, key: &CacheKey) -> Result<bool> {
        self.delete(key).await
    }

    async fn delete_pattern(&self, pattern: &str) -> Result<u32> {
        self.delete_pattern(pattern).await
    }

    async fn invalidate_accounts(&self, account_ids: &[i64]) -> Result<u32> {
        self.invalidate_accounts(account_ids).await
    }

    async fn clear_all(&self) -> Result<()> {
        self.clear_all().await
    }

    async fn get_stats(&self) -> Result<CacheStats> {
        self.get_stats().await
    }

    async fn test_connection(&self) -> Result<()> {
        self.test_connection().await
    }
}