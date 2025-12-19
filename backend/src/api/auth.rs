use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, ACCEPT, CONTENT_TYPE};
use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};
use tracing::{debug, warn};

#[derive(Debug, Clone)]
pub struct ApiAuth {
    pub token: String,
    pub base_url: String,
}

impl ApiAuth {
    pub fn new(token: String, base_url: String) -> Self {
        Self { token, base_url }
    }

    /// Create headers with authentication and standard API headers
    pub fn create_headers(&self) -> Result<HeaderMap> {
        let mut headers = HeaderMap::new();

        // Add authorization header
        let auth_value = format!("Bearer {}", self.token);
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&auth_value)
                .context("Failed to create authorization header")?,
        );

        // Add standard API headers
        headers.insert(
            ACCEPT,
            HeaderValue::from_static("application/vnd.api+json"),
        );
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );

        Ok(headers)
    }

    /// Validate the API token format
    pub fn validate_token(&self) -> Result<()> {
        if self.token.is_empty() {
            return Err(anyhow::anyhow!("API token cannot be empty"));
        }

        // Basic token format validation - Firefly III tokens are typically long strings
        if self.token.len() < 32 {
            warn!("API token seems unusually short, this might cause authentication issues");
        }

        Ok(())
    }

    /// Validate the base URL format
    pub fn validate_base_url(&self) -> Result<()> {
        let url = url::Url::parse(&self.base_url)
            .context("Invalid base URL format")?;

        if !url.scheme().starts_with("http") {
            return Err(anyhow::anyhow!("Base URL must use HTTP or HTTPS scheme"));
        }

        if url.host().is_none() {
            return Err(anyhow::anyhow!("Base URL must include a valid host"));
        }

        Ok(())
    }

    /// Get the full API endpoint URL
    pub fn get_endpoint_url(&self, endpoint: &str) -> Result<String> {
        let base = self.base_url.trim_end_matches('/');
        let endpoint = endpoint.trim_start_matches('/');
        
        // Ensure we have the API prefix
        let api_endpoint = if endpoint.starts_with("api/") {
            endpoint.to_string()
        } else {
            format!("api/v1/{}", endpoint)
        };

        Ok(format!("{}/{}", base, api_endpoint))
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiError {
    pub message: String,
    pub errors: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub data: T,
    pub meta: Option<serde_json::Value>,
    pub links: Option<serde_json::Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_auth_creation() {
        let auth = ApiAuth::new(
            "test_token_123456789".to_string(),
            "https://firefly.example.com".to_string(),
        );
        
        assert_eq!(auth.token, "test_token_123456789");
        assert_eq!(auth.base_url, "https://firefly.example.com");
    }

    #[test]
    fn test_create_headers() {
        let auth = ApiAuth::new(
            "test_token".to_string(),
            "https://firefly.example.com".to_string(),
        );
        
        let headers = auth.create_headers().unwrap();
        
        assert!(headers.contains_key(AUTHORIZATION));
        assert!(headers.contains_key(ACCEPT));
        assert!(headers.contains_key(CONTENT_TYPE));
        
        let auth_header = headers.get(AUTHORIZATION).unwrap().to_str().unwrap();
        assert_eq!(auth_header, "Bearer test_token");
    }

    #[test]
    fn test_validate_token() {
        let auth = ApiAuth::new(
            "valid_token_with_sufficient_length_123456789".to_string(),
            "https://firefly.example.com".to_string(),
        );
        assert!(auth.validate_token().is_ok());

        let empty_auth = ApiAuth::new(
            "".to_string(),
            "https://firefly.example.com".to_string(),
        );
        assert!(empty_auth.validate_token().is_err());
    }

    #[test]
    fn test_validate_base_url() {
        let valid_auth = ApiAuth::new(
            "token".to_string(),
            "https://firefly.example.com".to_string(),
        );
        assert!(valid_auth.validate_base_url().is_ok());

        let invalid_auth = ApiAuth::new(
            "token".to_string(),
            "not-a-url".to_string(),
        );
        assert!(invalid_auth.validate_base_url().is_err());

        let no_scheme_auth = ApiAuth::new(
            "token".to_string(),
            "firefly.example.com".to_string(),
        );
        assert!(no_scheme_auth.validate_base_url().is_err());
    }

    #[test]
    fn test_get_endpoint_url() {
        let auth = ApiAuth::new(
            "token".to_string(),
            "https://firefly.example.com".to_string(),
        );

        let url1 = auth.get_endpoint_url("accounts").unwrap();
        assert_eq!(url1, "https://firefly.example.com/api/v1/accounts");

        let url2 = auth.get_endpoint_url("/accounts").unwrap();
        assert_eq!(url2, "https://firefly.example.com/api/v1/accounts");

        let url3 = auth.get_endpoint_url("api/v1/accounts").unwrap();
        assert_eq!(url3, "https://firefly.example.com/api/v1/accounts");

        // Test with trailing slash in base URL
        let auth_with_slash = ApiAuth::new(
            "token".to_string(),
            "https://firefly.example.com/".to_string(),
        );
        let url4 = auth_with_slash.get_endpoint_url("accounts").unwrap();
        assert_eq!(url4, "https://firefly.example.com/api/v1/accounts");
    }
}