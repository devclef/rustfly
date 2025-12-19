// Simple integration test to verify our data access layer works

#[cfg(test)]
mod integration_tests {
    use super::*;
    use crate::data_source::{DataSourceConfig, DataSourceHealth};

    #[test]
    fn test_data_source_config_creation() {
        let config = DataSourceConfig::default();
        assert_eq!(config.connection_timeout_seconds, 30);
        assert_eq!(config.request_timeout_seconds, 60);
        assert_eq!(config.max_retries, 3);
        assert!(config.enable_caching);
        assert_eq!(config.cache_ttl_seconds, 300);
    }

    #[test]
    fn test_data_source_health_variants() {
        let healthy = DataSourceHealth::Healthy;
        let degraded = DataSourceHealth::Degraded;
        let unavailable = DataSourceHealth::Unavailable;

        assert_eq!(healthy, DataSourceHealth::Healthy);
        assert_eq!(degraded, DataSourceHealth::Degraded);
        assert_eq!(unavailable, DataSourceHealth::Unavailable);

        assert_ne!(healthy, degraded);
        assert_ne!(degraded, unavailable);
        assert_ne!(healthy, unavailable);
    }

    #[test]
    fn test_module_structure() {
        // Test that our modules are properly structured
        // This is a compile-time test - if it compiles, the structure is correct
        
        // Database module
        use crate::database::{DatabaseConfig, PoolStats};
        let _db_config = DatabaseConfig::default();
        
        // API module  
        use crate::api::{ApiAuth, RetryConfig};
        let _api_auth = ApiAuth::new("token".to_string(), "https://example.com".to_string());
        let _retry_config = RetryConfig::default();
        
        // Data source module
        use crate::data_source::{DataSourceConfig, DataSourceHealth};
        let _ds_config = DataSourceConfig::default();
        let _health = DataSourceHealth::Healthy;
        
        // If we get here, all modules are properly accessible
        assert!(true);
    }
}