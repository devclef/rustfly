use anyhow::Result;
use chrono::NaiveDate;
use firefly_reporting_backend::cache::{
    CacheManager, CacheManagerConfig, RedisCacheConfig, CachedAccountRepository, 
    CachedTransactionRepository, AccountRepository, TransactionRepository
};
use firefly_reporting_backend::data_source::FallbackDataSource;
use std::sync::Arc;
use tracing::{info, Level};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    info!("Starting cache demo");

    // Create cache manager (this would normally connect to Redis)
    let redis_config = RedisCacheConfig {
        url: "redis://localhost:6379".to_string(),
        ..Default::default()
    };
    let cache_config = CacheManagerConfig::default();
    
    // Note: This will fail if Redis is not running, but demonstrates the setup
    match CacheManager::new_with_redis(redis_config, cache_config) {
        Ok(cache_manager) => {
            let cache_manager = Arc::new(cache_manager);
            info!("Cache manager created successfully");

            // Test cache connection
            match cache_manager.test_connection().await {
                Ok(()) => info!("Cache connection test successful"),
                Err(e) => info!("Cache connection test failed: {}", e),
            }

            // Get cache stats
            match cache_manager.get_stats().await {
                Ok(stats) => info!("Cache stats: hits={}, misses={}, keys={}", 
                    stats.hits, stats.misses, stats.total_keys),
                Err(e) => info!("Failed to get cache stats: {}", e),
            }

            // Create a fallback data source (this would normally be configured with real credentials)
            let data_source = Arc::new(FallbackDataSource::new_with_defaults());

            // Create cached repositories
            let account_repo = CachedAccountRepository::new(data_source.clone(), cache_manager.clone());
            let transaction_repo = CachedTransactionRepository::new(data_source.clone(), cache_manager.clone());

            info!("Created cached repositories");

            // Demonstrate cache warming
            if let Err(e) = account_repo.warm_cache().await {
                info!("Account cache warming failed (expected if no data source): {}", e);
            }

            // Demonstrate transaction cache warming
            let start_date = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
            let end_date = NaiveDate::from_ymd_opt(2023, 12, 31).unwrap();
            let account_ids = vec![1, 2, 3];

            if let Err(e) = transaction_repo.warm_transaction_cache(&account_ids, (start_date, end_date)).await {
                info!("Transaction cache warming failed (expected if no data source): {}", e);
            }

            info!("Cache demo completed successfully");
        }
        Err(e) => {
            info!("Failed to create cache manager (Redis may not be running): {}", e);
            info!("This is expected in development environments without Redis");
        }
    }

    Ok(())
}