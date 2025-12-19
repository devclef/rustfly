use super::AppConfig;
use anyhow::{anyhow, Result};
use url::Url;

/// Validate the entire application configuration
pub fn validate_config(config: &AppConfig) -> Result<()> {
    validate_database_config(&config.database)?;
    validate_api_config(&config.api)?;
    validate_cache_config(&config.cache)?;
    validate_server_config(&config.server)?;
    validate_security_config(&config.security)?;
    
    // Cross-validation: ensure at least one data source is enabled
    if !config.database.enabled && !config.api.enabled {
        return Err(anyhow!(
            "At least one data source (database or API) must be enabled"
        ));
    }
    
    Ok(())
}

/// Validate database configuration
fn validate_database_config(config: &super::DatabaseConfig) -> Result<()> {
    if config.enabled {
        if let Some(url) = &config.url {
            validate_database_url(url)?;
        } else {
            return Err(anyhow!("Database URL is required when database is enabled"));
        }
    }
    
    if config.max_connections == 0 {
        return Err(anyhow!("Database max_connections must be greater than 0"));
    }
    
    if config.max_connections > 100 {
        return Err(anyhow!("Database max_connections should not exceed 100"));
    }
    
    if config.connection_timeout == 0 {
        return Err(anyhow!("Database connection_timeout must be greater than 0"));
    }
    
    if config.connection_timeout > 300 {
        return Err(anyhow!("Database connection_timeout should not exceed 300 seconds"));
    }
    
    Ok(())
}

/// Validate API configuration
fn validate_api_config(config: &super::ApiConfig) -> Result<()> {
    if config.enabled {
        if let Some(base_url) = &config.base_url {
            validate_api_url(base_url)?;
        } else {
            return Err(anyhow!("API base_url is required when API is enabled"));
        }
        
        if config.token.is_none() {
            return Err(anyhow!("API token is required when API is enabled"));
        }
    }
    
    if config.timeout == 0 {
        return Err(anyhow!("API timeout must be greater than 0"));
    }
    
    if config.timeout > 300 {
        return Err(anyhow!("API timeout should not exceed 300 seconds"));
    }
    
    if config.max_retries > 10 {
        return Err(anyhow!("API max_retries should not exceed 10"));
    }
    
    Ok(())
}

/// Validate cache configuration
fn validate_cache_config(config: &super::CacheConfig) -> Result<()> {
    validate_redis_url(&config.url)?;
    
    if config.default_ttl == 0 {
        return Err(anyhow!("Cache default_ttl must be greater than 0"));
    }
    
    if config.default_ttl > 86400 * 7 {
        return Err(anyhow!("Cache default_ttl should not exceed 7 days"));
    }
    
    if config.max_connections == 0 {
        return Err(anyhow!("Cache max_connections must be greater than 0"));
    }
    
    if config.max_connections > 100 {
        return Err(anyhow!("Cache max_connections should not exceed 100"));
    }
    
    Ok(())
}

/// Validate server configuration
fn validate_server_config(config: &super::ServerConfig) -> Result<()> {
    if config.host.is_empty() {
        return Err(anyhow!("Server host cannot be empty"));
    }
    
    if config.port == 0 {
        return Err(anyhow!("Server port must be greater than 0"));
    }
    
    if config.port < 1024 && config.host != "127.0.0.1" && config.host != "localhost" {
        return Err(anyhow!("Server port below 1024 requires root privileges"));
    }
    
    if config.request_timeout == 0 {
        return Err(anyhow!("Server request_timeout must be greater than 0"));
    }
    
    if config.request_timeout > 300 {
        return Err(anyhow!("Server request_timeout should not exceed 300 seconds"));
    }
    
    if config.max_body_size == 0 {
        return Err(anyhow!("Server max_body_size must be greater than 0"));
    }
    
    if config.max_body_size > 100 * 1024 * 1024 {
        return Err(anyhow!("Server max_body_size should not exceed 100MB"));
    }
    
    Ok(())
}

/// Validate security configuration
fn validate_security_config(config: &super::SecurityConfig) -> Result<()> {
    if config.session_timeout == 0 {
        return Err(anyhow!("Security session_timeout must be greater than 0"));
    }
    
    if config.session_timeout > 86400 * 30 {
        return Err(anyhow!("Security session_timeout should not exceed 30 days"));
    }
    
    // Validate CORS origins
    for origin in &config.cors_origins {
        if origin != "*" {
            validate_cors_origin(origin)?;
        }
    }
    
    Ok(())
}

/// Validate database URL format
fn validate_database_url(url: &str) -> Result<()> {
    let parsed = Url::parse(url)
        .map_err(|e| anyhow!("Invalid database URL format: {}", e))?;
    
    match parsed.scheme() {
        "postgresql" | "postgres" | "mysql" => {},
        scheme => return Err(anyhow!("Unsupported database scheme: {}", scheme)),
    }
    
    if parsed.host().is_none() {
        return Err(anyhow!("Database URL must include a host"));
    }
    
    Ok(())
}

/// Validate API URL format
fn validate_api_url(url: &str) -> Result<()> {
    let parsed = Url::parse(url)
        .map_err(|e| anyhow!("Invalid API URL format: {}", e))?;
    
    match parsed.scheme() {
        "http" | "https" => {},
        scheme => return Err(anyhow!("API URL must use http or https scheme, got: {}", scheme)),
    }
    
    if parsed.host().is_none() {
        return Err(anyhow!("API URL must include a host"));
    }
    
    Ok(())
}

/// Validate Redis URL format
fn validate_redis_url(url: &str) -> Result<()> {
    let parsed = Url::parse(url)
        .map_err(|e| anyhow!("Invalid Redis URL format: {}", e))?;
    
    match parsed.scheme() {
        "redis" | "rediss" => {},
        scheme => return Err(anyhow!("Redis URL must use redis or rediss scheme, got: {}", scheme)),
    }
    
    if parsed.host().is_none() {
        return Err(anyhow!("Redis URL must include a host"));
    }
    
    Ok(())
}

/// Validate CORS origin format
fn validate_cors_origin(origin: &str) -> Result<()> {
    if origin.is_empty() {
        return Err(anyhow!("CORS origin cannot be empty"));
    }
    
    // Allow localhost patterns for development
    if origin.starts_with("http://localhost:") || origin.starts_with("https://localhost:") {
        return Ok(());
    }
    
    // Validate as URL
    let parsed = Url::parse(origin)
        .map_err(|e| anyhow!("Invalid CORS origin format: {}", e))?;
    
    match parsed.scheme() {
        "http" | "https" => {},
        scheme => return Err(anyhow!("CORS origin must use http or https scheme, got: {}", scheme)),
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_valid_database_urls() {
        assert!(validate_database_url("postgresql://user:pass@localhost:5432/db").is_ok());
        assert!(validate_database_url("postgres://user@localhost/db").is_ok());
        assert!(validate_database_url("mysql://user:pass@localhost:3306/db").is_ok());
    }
    
    #[test]
    fn test_invalid_database_urls() {
        assert!(validate_database_url("invalid_url").is_err());
        assert!(validate_database_url("http://localhost").is_err());
        assert!(validate_database_url("postgresql://").is_err());
    }
    
    #[test]
    fn test_valid_api_urls() {
        assert!(validate_api_url("https://firefly.example.com").is_ok());
        assert!(validate_api_url("http://localhost:8080").is_ok());
        assert!(validate_api_url("https://api.firefly.com/v1").is_ok());
    }
    
    #[test]
    fn test_invalid_api_urls() {
        assert!(validate_api_url("invalid_url").is_err());
        assert!(validate_api_url("ftp://example.com").is_err());
        assert!(validate_api_url("https://").is_err());
    }
    
    #[test]
    fn test_valid_redis_urls() {
        assert!(validate_redis_url("redis://localhost:6379").is_ok());
        assert!(validate_redis_url("rediss://user:pass@redis.example.com:6380/0").is_ok());
        assert!(validate_redis_url("redis://localhost").is_ok());
    }
    
    #[test]
    fn test_invalid_redis_urls() {
        assert!(validate_redis_url("invalid_url").is_err());
        assert!(validate_redis_url("http://localhost").is_err());
        assert!(validate_redis_url("redis://").is_err());
    }
    
    #[test]
    fn test_config_validation() {
        let mut config = AppConfig::default();
        
        // Should fail - no data sources enabled
        assert!(validate_config(&config).is_err());
        
        // Enable database but don't provide URL
        config.database.enabled = true;
        assert!(validate_config(&config).is_err());
        
        // Provide valid database URL
        config.database.url = Some("postgresql://user:pass@localhost/db".to_string());
        assert!(validate_config(&config).is_ok());
    }
    
    #[test]
    fn test_cors_origin_validation() {
        assert!(validate_cors_origin("https://example.com").is_ok());
        assert!(validate_cors_origin("http://localhost:3000").is_ok());
        assert!(validate_cors_origin("https://localhost:8080").is_ok());
        
        assert!(validate_cors_origin("").is_err());
        assert!(validate_cors_origin("invalid_url").is_err());
        assert!(validate_cors_origin("ftp://example.com").is_err());
    }
}