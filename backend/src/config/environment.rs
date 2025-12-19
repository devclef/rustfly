use super::AppConfig;
use anyhow::Result;
use std::env;
use tracing::{debug, info};

/// Load configuration from environment variables
pub fn load_from_env(config: &mut AppConfig) -> Result<()> {
    info!("Loading configuration from environment variables");
    
    // Load .env file if it exists
    if let Err(e) = dotenvy::dotenv() {
        debug!("No .env file found or error loading it: {}", e);
    }
    
    load_database_config(&mut config.database);
    load_api_config(&mut config.api);
    load_cache_config(&mut config.cache);
    load_server_config(&mut config.server);
    load_security_config(&mut config.security);
    
    Ok(())
}

/// Load database configuration from environment
fn load_database_config(config: &mut super::DatabaseConfig) {
    if let Ok(url) = env::var("DATABASE_URL") {
        config.url = Some(url);
        config.enabled = true;
        debug!("Database URL loaded from environment");
    }
    
    if let Ok(enabled) = env::var("DATABASE_ENABLED") {
        config.enabled = enabled.parse().unwrap_or(config.enabled);
    }
    
    if let Ok(max_conn) = env::var("DATABASE_MAX_CONNECTIONS") {
        if let Ok(value) = max_conn.parse() {
            config.max_connections = value;
        }
    }
    
    if let Ok(timeout) = env::var("DATABASE_CONNECTION_TIMEOUT") {
        if let Ok(value) = timeout.parse() {
            config.connection_timeout = value;
        }
    }
}

/// Load API configuration from environment
fn load_api_config(config: &mut super::ApiConfig) {
    if let Ok(base_url) = env::var("FIREFLY_API_URL") {
        config.base_url = Some(base_url);
        config.enabled = true;
        debug!("Firefly API URL loaded from environment");
    }
    
    if let Ok(token) = env::var("FIREFLY_API_TOKEN") {
        config.token = Some(token);
        config.enabled = true;
        debug!("Firefly API token loaded from environment");
    }
    
    if let Ok(enabled) = env::var("FIREFLY_API_ENABLED") {
        config.enabled = enabled.parse().unwrap_or(config.enabled);
    }
    
    if let Ok(timeout) = env::var("FIREFLY_API_TIMEOUT") {
        if let Ok(value) = timeout.parse() {
            config.timeout = value;
        }
    }
    
    if let Ok(retries) = env::var("FIREFLY_API_MAX_RETRIES") {
        if let Ok(value) = retries.parse() {
            config.max_retries = value;
        }
    }
}

/// Load cache configuration from environment
fn load_cache_config(config: &mut super::CacheConfig) {
    if let Ok(url) = env::var("REDIS_URL") {
        config.url = url;
        config.enabled = true;
        debug!("Redis URL loaded from environment");
    }
    
    if let Ok(enabled) = env::var("CACHE_ENABLED") {
        config.enabled = enabled.parse().unwrap_or(config.enabled);
    }
    
    if let Ok(ttl) = env::var("CACHE_DEFAULT_TTL") {
        if let Ok(value) = ttl.parse() {
            config.default_ttl = value;
        }
    }
    
    if let Ok(max_conn) = env::var("CACHE_MAX_CONNECTIONS") {
        if let Ok(value) = max_conn.parse() {
            config.max_connections = value;
        }
    }
}

/// Load server configuration from environment
fn load_server_config(config: &mut super::ServerConfig) {
    if let Ok(host) = env::var("SERVER_HOST") {
        config.host = host;
    }
    
    if let Ok(port) = env::var("SERVER_PORT") {
        if let Ok(value) = port.parse() {
            config.port = value;
        }
    }
    
    // Also check PORT for compatibility with cloud platforms
    if let Ok(port) = env::var("PORT") {
        if let Ok(value) = port.parse() {
            config.port = value;
        }
    }
    
    if let Ok(timeout) = env::var("SERVER_REQUEST_TIMEOUT") {
        if let Ok(value) = timeout.parse() {
            config.request_timeout = value;
        }
    }
    
    if let Ok(max_size) = env::var("SERVER_MAX_BODY_SIZE") {
        if let Ok(value) = max_size.parse() {
            config.max_body_size = value;
        }
    }
}

/// Load security configuration from environment
fn load_security_config(config: &mut super::SecurityConfig) {
    if let Ok(timeout) = env::var("SESSION_TIMEOUT") {
        if let Ok(value) = timeout.parse() {
            config.session_timeout = value;
        }
    }
    
    if let Ok(https_only) = env::var("HTTPS_ONLY") {
        config.https_only = https_only.parse().unwrap_or(config.https_only);
    }
    
    if let Ok(origins) = env::var("CORS_ORIGINS") {
        config.cors_origins = origins
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }
    
    // Load encryption key material (will be processed by encryption service)
    if env::var("FIREFLY_REPORTING_ENCRYPTION_KEY").is_ok() || env::var("ENCRYPTION_KEY").is_ok() {
        debug!("Encryption key available from environment");
    }
}

/// Get environment-specific configuration suggestions
pub fn get_env_suggestions() -> Vec<(String, String)> {
    vec![
        ("DATABASE_URL".to_string(), "postgresql://user:password@localhost:5432/firefly".to_string()),
        ("FIREFLY_API_URL".to_string(), "https://your-firefly-instance.com".to_string()),
        ("FIREFLY_API_TOKEN".to_string(), "your-firefly-api-token".to_string()),
        ("REDIS_URL".to_string(), "redis://localhost:6379".to_string()),
        ("SERVER_HOST".to_string(), "0.0.0.0".to_string()),
        ("SERVER_PORT".to_string(), "8080".to_string()),
        ("FIREFLY_REPORTING_ENCRYPTION_KEY".to_string(), "your-32-character-encryption-key".to_string()),
        ("CORS_ORIGINS".to_string(), "http://localhost:3000,https://your-frontend.com".to_string()),
    ]
}

/// Check which environment variables are currently set
pub fn check_env_status() -> Vec<(String, bool, Option<String>)> {
    let vars = vec![
        "DATABASE_URL",
        "FIREFLY_API_URL", 
        "FIREFLY_API_TOKEN",
        "REDIS_URL",
        "SERVER_HOST",
        "SERVER_PORT",
        "PORT",
        "FIREFLY_REPORTING_ENCRYPTION_KEY",
        "ENCRYPTION_KEY",
        "CORS_ORIGINS",
        "HTTPS_ONLY",
        "SESSION_TIMEOUT",
    ];
    
    vars.into_iter()
        .map(|var| {
            match env::var(var) {
                Ok(value) => {
                    // Mask sensitive values
                    let display_value = if var.contains("TOKEN") || var.contains("KEY") || var.contains("PASSWORD") {
                        Some(format!("{}***", &value[..value.len().min(4)]))
                    } else {
                        Some(value)
                    };
                    (var.to_string(), true, display_value)
                },
                Err(_) => (var.to_string(), false, None),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    
    #[test]
    fn test_load_database_config() {
        env::set_var("DATABASE_URL", "postgresql://test:test@localhost/test");
        env::set_var("DATABASE_MAX_CONNECTIONS", "20");
        
        let mut config = super::super::DatabaseConfig::default();
        load_database_config(&mut config);
        
        assert_eq!(config.url, Some("postgresql://test:test@localhost/test".to_string()));
        assert_eq!(config.max_connections, 20);
        assert!(config.enabled);
        
        env::remove_var("DATABASE_URL");
        env::remove_var("DATABASE_MAX_CONNECTIONS");
    }
    
    #[test]
    fn test_load_api_config() {
        env::set_var("FIREFLY_API_URL", "https://test.firefly.com");
        env::set_var("FIREFLY_API_TOKEN", "test_token");
        env::set_var("FIREFLY_API_TIMEOUT", "60");
        
        let mut config = super::super::ApiConfig::default();
        load_api_config(&mut config);
        
        assert_eq!(config.base_url, Some("https://test.firefly.com".to_string()));
        assert_eq!(config.token, Some("test_token".to_string()));
        assert_eq!(config.timeout, 60);
        assert!(config.enabled);
        
        env::remove_var("FIREFLY_API_URL");
        env::remove_var("FIREFLY_API_TOKEN");
        env::remove_var("FIREFLY_API_TIMEOUT");
    }
    
    #[test]
    fn test_load_server_config() {
        env::set_var("SERVER_HOST", "127.0.0.1");
        env::set_var("PORT", "9000");
        
        let mut config = super::super::ServerConfig::default();
        load_server_config(&mut config);
        
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 9000);
        
        env::remove_var("SERVER_HOST");
        env::remove_var("PORT");
    }
    
    #[test]
    fn test_env_status_check() {
        env::set_var("TEST_TOKEN", "secret123");
        env::set_var("TEST_URL", "https://example.com");
        
        let status = check_env_status();
        
        // Find our test variables
        let token_status = status.iter().find(|(name, _, _)| name.contains("TOKEN"));
        let _url_status = status.iter().find(|(name, _, _)| name == "TEST_URL");
        
        // Token should be masked
        if let Some((_, set, value)) = token_status {
            if *set && value.is_some() {
                assert!(value.as_ref().unwrap().ends_with("***"));
            }
        }
        
        env::remove_var("TEST_TOKEN");
        env::remove_var("TEST_URL");
    }
}