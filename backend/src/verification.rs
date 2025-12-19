// Verification module to demonstrate the data access layer functionality

#[cfg(test)]
mod verification_tests {
    use crate::data_source::{DataSourceConfig, DataSourceHealth};
    use crate::database::DatabaseConfig;
    use crate::api::{ApiAuth, FireflyApiConfig, RetryConfig};
    use std::time::Duration;

    #[test]
    fn test_data_access_layer_components() {
        // Test DataSourceConfig
        let ds_config = DataSourceConfig {
            connection_timeout_seconds: 30,
            request_timeout_seconds: 60,
            max_retries: 3,
            enable_caching: true,
            cache_ttl_seconds: 300,
        };
        assert_eq!(ds_config.connection_timeout_seconds, 30);
        assert!(ds_config.enable_caching);

        // Test DatabaseConfig
        let db_config = DatabaseConfig {
            url: "postgresql://user:pass@localhost:5432/firefly".to_string(),
            max_connections: 10,
            min_connections: 1,
            connect_timeout: Duration::from_secs(30),
            idle_timeout: Duration::from_secs(600),
            max_lifetime: Duration::from_secs(1800),
        };
        assert_eq!(db_config.max_connections, 10);
        assert_eq!(db_config.connect_timeout, Duration::from_secs(30));

        // Test ApiAuth
        let api_auth = ApiAuth::new(
            "test_token_12345".to_string(),
            "https://firefly.example.com".to_string(),
        );
        assert_eq!(api_auth.token, "test_token_12345");
        assert_eq!(api_auth.base_url, "https://firefly.example.com");

        // Test FireflyApiConfig
        let api_config = FireflyApiConfig {
            auth: api_auth,
            retry_config: RetryConfig::default(),
            rate_limit_per_minute: 60,
            timeout_seconds: 30,
        };
        assert_eq!(api_config.rate_limit_per_minute, 60);
        assert_eq!(api_config.timeout_seconds, 30);

        // Test DataSourceHealth
        let health_states = vec![
            DataSourceHealth::Healthy,
            DataSourceHealth::Degraded,
            DataSourceHealth::Unavailable,
        ];
        assert_eq!(health_states.len(), 3);
        assert_eq!(health_states[0], DataSourceHealth::Healthy);
    }

    #[test]
    fn test_api_auth_functionality() {
        let auth = ApiAuth::new(
            "valid_token_with_sufficient_length_123456789".to_string(),
            "https://firefly.example.com".to_string(),
        );

        // Test token validation
        assert!(auth.validate_token().is_ok());

        // Test URL validation
        assert!(auth.validate_base_url().is_ok());

        // Test endpoint URL generation
        let endpoint_url = auth.get_endpoint_url("accounts").unwrap();
        assert_eq!(endpoint_url, "https://firefly.example.com/api/v1/accounts");

        // Test headers creation
        let headers = auth.create_headers().unwrap();
        assert!(headers.contains_key("authorization"));
        assert!(headers.contains_key("accept"));
        assert!(headers.contains_key("content-type"));
    }

    #[test]
    fn test_retry_config() {
        let retry_config = RetryConfig::default();
        assert_eq!(retry_config.max_attempts, 3);
        assert_eq!(retry_config.base_delay, Duration::from_millis(1000));
        assert_eq!(retry_config.backoff_multiplier, 2.0);
        assert!(retry_config.jitter);

        let custom_config = RetryConfig::new(5);
        assert_eq!(custom_config.max_attempts, 5);
    }

    #[test]
    fn test_data_source_config_defaults() {
        let config = DataSourceConfig::default();
        assert_eq!(config.connection_timeout_seconds, 30);
        assert_eq!(config.request_timeout_seconds, 60);
        assert_eq!(config.max_retries, 3);
        assert!(config.enable_caching);
        assert_eq!(config.cache_ttl_seconds, 300);
    }
}