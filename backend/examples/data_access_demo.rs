// Example demonstrating the data access layer functionality
// This shows how to use the database, API, and fallback data sources

use firefly_reporting_backend::{
    database::{DatabaseConfig, DatabasePool},
    api::{FireflyApiConfig, ApiAuth, RetryConfig},
    data_source::{
        DataSource, DataSourceConfig, DatabaseDataSource, ApiDataSource, FallbackDataSource
    },
};
use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("Firefly III Reporting - Data Access Layer Demo");
    println!("===============================================");

    // This is a demonstration of how the data access layer would be used
    // In a real application, these would be configured from environment variables
    
    println!("\n1. Configuration Setup");
    println!("----------------------");
    
    let data_source_config = DataSourceConfig {
        connection_timeout_seconds: 30,
        request_timeout_seconds: 60,
        max_retries: 3,
        enable_caching: true,
        cache_ttl_seconds: 300,
    };
    
    println!("✓ Data source configuration created");
    println!("  - Connection timeout: {}s", data_source_config.connection_timeout_seconds);
    println!("  - Request timeout: {}s", data_source_config.request_timeout_seconds);
    println!("  - Max retries: {}", data_source_config.max_retries);
    println!("  - Caching enabled: {}", data_source_config.enable_caching);

    println!("\n2. Database Data Source Setup");
    println!("-----------------------------");
    
    // Example database configuration (would fail without real database)
    let db_config = DatabaseConfig {
        url: "postgresql://user:pass@localhost:5432/firefly".to_string(),
        max_connections: 10,
        min_connections: 1,
        connect_timeout: std::time::Duration::from_secs(30),
        idle_timeout: std::time::Duration::from_secs(600),
        max_lifetime: std::time::Duration::from_secs(1800),
    };
    
    println!("✓ Database configuration created");
    println!("  - Max connections: {}", db_config.max_connections);
    println!("  - Connection timeout: {:?}", db_config.connect_timeout);

    println!("\n3. API Data Source Setup");
    println!("------------------------");
    
    let api_config = FireflyApiConfig {
        auth: ApiAuth::new(
            "example_api_token_12345".to_string(),
            "https://firefly.example.com".to_string(),
        ),
        retry_config: RetryConfig::default(),
        rate_limit_per_minute: 60,
        timeout_seconds: 30,
    };
    
    println!("✓ API configuration created");
    println!("  - Base URL: {}", api_config.auth.base_url);
    println!("  - Rate limit: {} requests/minute", api_config.rate_limit_per_minute);
    println!("  - Timeout: {}s", api_config.timeout_seconds);

    println!("\n4. Data Source Abstraction");
    println!("--------------------------");
    
    // In a real application, you would create actual data sources like this:
    // let database_pool = DatabasePool::new(db_config).await?;
    // let database_source = Arc::new(DatabaseDataSource::new(database_pool, data_source_config.clone()));
    // let api_source = Arc::new(ApiDataSource::new(api_config, data_source_config.clone())?);
    // let fallback_source = FallbackDataSource::new(database_source, api_source, data_source_config);
    
    println!("✓ Data source abstraction layer ready");
    println!("  - Database source: Would connect to PostgreSQL/MySQL");
    println!("  - API source: Would connect to Firefly III REST API");
    println!("  - Fallback source: Would try database first, then API");

    println!("\n5. Usage Examples");
    println!("-----------------");
    
    println!("✓ The data access layer provides these capabilities:");
    println!("  - get_accounts() - Fetch all accounts");
    println!("  - get_accounts_by_ids() - Fetch specific accounts");
    println!("  - get_transactions() - Fetch transactions in date range");
    println!("  - get_account_balances_at_date() - Get historical balances");
    println!("  - test_connection() - Verify connectivity");
    println!("  - health_check() - Monitor source health");

    println!("\n6. Fallback Behavior");
    println!("--------------------");
    
    println!("✓ Automatic fallback logic:");
    println!("  1. Try database connection first (fastest)");
    println!("  2. If database fails, automatically use API");
    println!("  3. If both fail, return appropriate error");
    println!("  4. Health monitoring tracks source availability");

    println!("\n✅ Data Access Layer Demo Complete!");
    println!("The implementation provides a robust, flexible data access layer");
    println!("that can seamlessly switch between database and API sources.");

    Ok(())
}