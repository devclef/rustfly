use axum::{
    extract::Request,
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use std::collections::HashMap;
use tracing::{error, warn, info};
use uuid::Uuid;

/// Comprehensive error types for the application
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Database error: {message}")]
    Database { message: String, source: Option<Box<dyn std::error::Error + Send + Sync>> },
    
    #[error("API error: {message}")]
    Api { message: String, status_code: u16 },
    
    #[error("Validation error: {message}")]
    Validation { message: String, field: Option<String> },
    
    #[error("Authentication error: {message}")]
    Authentication { message: String },
    
    #[error("Authorization error: {message}")]
    Authorization { message: String },
    
    #[error("Configuration error: {message}")]
    Configuration { message: String },
    
    #[error("Cache error: {message}")]
    Cache { message: String },
    
    #[error("Network error: {message}")]
    Network { message: String },
    
    #[error("Rate limit exceeded: {message}")]
    RateLimit { message: String, retry_after: Option<u64> },
    
    #[error("Internal server error: {message}")]
    Internal { message: String, correlation_id: String },
    
    #[error("Service unavailable: {message}")]
    ServiceUnavailable { message: String, service: String },
    
    #[error("Timeout error: {message}")]
    Timeout { message: String, operation: String },
}

impl AppError {
    /// Create a database error
    pub fn database(message: impl Into<String>) -> Self {
        Self::Database {
            message: message.into(),
            source: None,
        }
    }
    
    /// Create a database error with source
    pub fn database_with_source(
        message: impl Into<String>,
        source: Box<dyn std::error::Error + Send + Sync>,
    ) -> Self {
        Self::Database {
            message: message.into(),
            source: Some(source),
        }
    }
    
    /// Create an API error
    pub fn api(message: impl Into<String>, status_code: u16) -> Self {
        Self::Api {
            message: message.into(),
            status_code,
        }
    }
    
    /// Create a validation error
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation {
            message: message.into(),
            field: None,
        }
    }
    
    /// Create a validation error with field
    pub fn validation_field(message: impl Into<String>, field: impl Into<String>) -> Self {
        Self::Validation {
            message: message.into(),
            field: Some(field.into()),
        }
    }
    
    /// Create an authentication error
    pub fn authentication(message: impl Into<String>) -> Self {
        Self::Authentication {
            message: message.into(),
        }
    }
    
    /// Create an authorization error
    pub fn authorization(message: impl Into<String>) -> Self {
        Self::Authorization {
            message: message.into(),
        }
    }
    
    /// Create a configuration error
    pub fn configuration(message: impl Into<String>) -> Self {
        Self::Configuration {
            message: message.into(),
        }
    }
    
    /// Create a cache error
    pub fn cache(message: impl Into<String>) -> Self {
        Self::Cache {
            message: message.into(),
        }
    }
    
    /// Create a network error
    pub fn network(message: impl Into<String>) -> Self {
        Self::Network {
            message: message.into(),
        }
    }
    
    /// Create a rate limit error
    pub fn rate_limit(message: impl Into<String>, retry_after: Option<u64>) -> Self {
        Self::RateLimit {
            message: message.into(),
            retry_after,
        }
    }
    
    /// Create an internal error
    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal {
            message: message.into(),
            correlation_id: Uuid::new_v4().to_string(),
        }
    }
    
    /// Create a service unavailable error
    pub fn service_unavailable(message: impl Into<String>, service: impl Into<String>) -> Self {
        Self::ServiceUnavailable {
            message: message.into(),
            service: service.into(),
        }
    }
    
    /// Create a timeout error
    pub fn timeout(message: impl Into<String>, operation: impl Into<String>) -> Self {
        Self::Timeout {
            message: message.into(),
            operation: operation.into(),
        }
    }
    
    /// Get the HTTP status code for this error
    pub fn status_code(&self) -> StatusCode {
        match self {
            AppError::Database { .. } => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::Api { status_code, .. } => {
                StatusCode::from_u16(*status_code).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR)
            }
            AppError::Validation { .. } => StatusCode::BAD_REQUEST,
            AppError::Authentication { .. } => StatusCode::UNAUTHORIZED,
            AppError::Authorization { .. } => StatusCode::FORBIDDEN,
            AppError::Configuration { .. } => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::Cache { .. } => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::Network { .. } => StatusCode::BAD_GATEWAY,
            AppError::RateLimit { .. } => StatusCode::TOO_MANY_REQUESTS,
            AppError::Internal { .. } => StatusCode::INTERNAL_SERVER_ERROR,
            AppError::ServiceUnavailable { .. } => StatusCode::SERVICE_UNAVAILABLE,
            AppError::Timeout { .. } => StatusCode::REQUEST_TIMEOUT,
        }
    }
    
    /// Get the error code for this error
    pub fn error_code(&self) -> &'static str {
        match self {
            AppError::Database { .. } => "DATABASE_ERROR",
            AppError::Api { .. } => "API_ERROR",
            AppError::Validation { .. } => "VALIDATION_ERROR",
            AppError::Authentication { .. } => "AUTHENTICATION_ERROR",
            AppError::Authorization { .. } => "AUTHORIZATION_ERROR",
            AppError::Configuration { .. } => "CONFIGURATION_ERROR",
            AppError::Cache { .. } => "CACHE_ERROR",
            AppError::Network { .. } => "NETWORK_ERROR",
            AppError::RateLimit { .. } => "RATE_LIMIT_ERROR",
            AppError::Internal { .. } => "INTERNAL_ERROR",
            AppError::ServiceUnavailable { .. } => "SERVICE_UNAVAILABLE",
            AppError::Timeout { .. } => "TIMEOUT_ERROR",
        }
    }
    
    /// Get suggested actions for this error
    pub fn suggested_actions(&self) -> Vec<String> {
        match self {
            AppError::Database { .. } => vec![
                "Check database connection".to_string(),
                "Verify database credentials".to_string(),
                "Try again in a few moments".to_string(),
            ],
            AppError::Api { .. } => vec![
                "Check API endpoint configuration".to_string(),
                "Verify API credentials".to_string(),
                "Try again later".to_string(),
            ],
            AppError::Validation { field, .. } => {
                let mut actions = vec!["Check your input data".to_string()];
                if let Some(field) = field {
                    actions.push(format!("Verify the '{}' field", field));
                }
                actions.push("Refer to the API documentation".to_string());
                actions
            }
            AppError::Authentication { .. } => vec![
                "Check your credentials".to_string(),
                "Ensure you are logged in".to_string(),
                "Try logging in again".to_string(),
            ],
            AppError::Authorization { .. } => vec![
                "Check your permissions".to_string(),
                "Contact an administrator".to_string(),
            ],
            AppError::Configuration { .. } => vec![
                "Check application configuration".to_string(),
                "Verify environment variables".to_string(),
                "Contact system administrator".to_string(),
            ],
            AppError::Cache { .. } => vec![
                "Try again in a few moments".to_string(),
                "Clear your browser cache".to_string(),
            ],
            AppError::Network { .. } => vec![
                "Check your internet connection".to_string(),
                "Verify server is accessible".to_string(),
                "Try again later".to_string(),
            ],
            AppError::RateLimit { retry_after, .. } => {
                let mut actions = vec!["Reduce request frequency".to_string()];
                if let Some(seconds) = retry_after {
                    actions.push(format!("Wait {} seconds before retrying", seconds));
                } else {
                    actions.push("Wait a moment before retrying".to_string());
                }
                actions
            }
            AppError::Internal { correlation_id, .. } => vec![
                "Try again later".to_string(),
                format!("Contact support with correlation ID: {}", correlation_id),
            ],
            AppError::ServiceUnavailable { service, .. } => vec![
                format!("Wait for {} service to become available", service),
                "Try again in a few minutes".to_string(),
                "Check service status page".to_string(),
            ],
            AppError::Timeout { operation, .. } => vec![
                format!("Retry the {} operation", operation),
                "Check your connection speed".to_string(),
                "Try with a smaller request".to_string(),
            ],
        }
    }
    
    /// Check if this error should be logged as an error (vs warning/info)
    pub fn should_log_as_error(&self) -> bool {
        matches!(
            self,
            AppError::Database { .. }
                | AppError::Configuration { .. }
                | AppError::Internal { .. }
                | AppError::ServiceUnavailable { .. }
        )
    }
    
    /// Check if this error contains sensitive information that should not be exposed
    pub fn contains_sensitive_info(&self) -> bool {
        matches!(
            self,
            AppError::Database { .. } | AppError::Configuration { .. } | AppError::Internal { .. }
        )
    }
    
    /// Get a sanitized message safe for client consumption
    pub fn client_message(&self) -> String {
        if self.contains_sensitive_info() {
            match self {
                AppError::Database { .. } => "A database error occurred".to_string(),
                AppError::Configuration { .. } => "A configuration error occurred".to_string(),
                AppError::Internal { .. } => "An internal server error occurred".to_string(),
                _ => "An error occurred".to_string(),
            }
        } else {
            self.to_string()
        }
    }
}

/// Convert various error types to AppError
impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::database_with_source("Database operation failed", Box::new(err))
    }
}

impl From<reqwest::Error> for AppError {
    fn from(err: reqwest::Error) -> Self {
        if err.is_timeout() {
            AppError::timeout("HTTP request timed out", "HTTP request")
        } else if err.is_connect() {
            AppError::network(format!("Failed to connect: {}", err))
        } else {
            AppError::api(format!("HTTP request failed: {}", err), 500)
        }
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        AppError::validation(format!("JSON parsing error: {}", err))
    }
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        AppError::internal(format!("Unexpected error: {}", err))
    }
}

/// Implement IntoResponse for AppError to handle HTTP responses
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        
        // Log the error appropriately
        if self.should_log_as_error() {
            error!("Application error: {} ({})", self, self.error_code());
        } else {
            warn!("Application warning: {} ({})", self, self.error_code());
        }
        
        // Create error response
        let mut response_data = json!({
            "error_code": self.error_code(),
            "message": self.client_message(),
            "suggested_actions": self.suggested_actions(),
            "timestamp": chrono::Utc::now().to_rfc3339(),
        });
        
        // Add additional fields for specific error types
        match &self {
            AppError::Validation { field, .. } => {
                if let Some(field) = field {
                    response_data["field"] = json!(field);
                }
            }
            AppError::RateLimit { retry_after, .. } => {
                if let Some(seconds) = retry_after {
                    response_data["retry_after"] = json!(seconds);
                }
            }
            AppError::Internal { correlation_id, .. } => {
                response_data["correlation_id"] = json!(correlation_id);
            }
            AppError::ServiceUnavailable { service, .. } => {
                response_data["service"] = json!(service);
            }
            AppError::Timeout { operation, .. } => {
                response_data["operation"] = json!(operation);
            }
            _ => {}
        }
        
        (status, Json(response_data)).into_response()
    }
}

/// Global error handling middleware
pub async fn error_handling_middleware(
    request: Request,
    next: Next,
) -> Response {
    // Add correlation ID to request if not present
    let correlation_id = request
        .headers()
        .get("x-correlation-id")
        .and_then(|h| h.to_str().ok())
        .unwrap_or_else(|| {
            let id = Uuid::new_v4().to_string();
            id.as_str()
        })
        .to_string();
    
    // Process the request
    let response = next.run(request).await;
    
    // Log based on response status
    match response.status() {
        status if status.is_success() => {
            info!("Request completed successfully");
        }
        status if status.is_client_error() => {
            warn!("Client error: {}", status);
        }
        status if status.is_server_error() => {
            error!("Server error: {} (correlation_id: {})", status, correlation_id);
        }
        _ => {}
    }
    
    response
}

/// Graceful degradation strategies
pub struct GracefulDegradation;

impl GracefulDegradation {
    /// Handle database unavailability
    pub fn handle_database_unavailable() -> AppError {
        AppError::service_unavailable(
            "Database is temporarily unavailable. Using cached data where possible.",
            "database",
        )
    }
    
    /// Handle cache unavailability
    pub fn handle_cache_unavailable() -> AppError {
        AppError::cache("Cache is unavailable. Performance may be reduced.")
    }
    
    /// Handle API unavailability
    pub fn handle_api_unavailable(api_name: &str) -> AppError {
        AppError::service_unavailable(
            format!("{} API is temporarily unavailable. Some features may be limited.", api_name),
            api_name,
        )
    }
    
    /// Provide fallback data when primary data source fails
    pub fn provide_fallback_data<T: Default>() -> T {
        warn!("Using fallback data due to primary data source failure");
        T::default()
    }
    
    /// Check if a service should be considered healthy for graceful degradation
    pub fn is_service_healthy(service_name: &str, error_count: u32, time_window_minutes: u32) -> bool {
        let threshold = match service_name {
            "database" => 5,  // Allow 5 errors per window for database
            "cache" => 10,    // Allow 10 errors per window for cache (less critical)
            "api" => 3,       // Allow 3 errors per window for external APIs
            _ => 5,           // Default threshold
        };
        
        error_count < threshold
    }
}

/// Error metrics for monitoring
pub struct ErrorMetrics {
    error_counts: HashMap<String, u32>,
}

impl ErrorMetrics {
    pub fn new() -> Self {
        Self {
            error_counts: HashMap::new(),
        }
    }
    
    /// Record an error occurrence
    pub fn record_error(&mut self, error_code: &str) {
        *self.error_counts.entry(error_code.to_string()).or_insert(0) += 1;
    }
    
    /// Get error count for a specific error type
    pub fn get_error_count(&self, error_code: &str) -> u32 {
        self.error_counts.get(error_code).copied().unwrap_or(0)
    }
    
    /// Get all error counts
    pub fn get_all_error_counts(&self) -> &HashMap<String, u32> {
        &self.error_counts
    }
    
    /// Reset error counts
    pub fn reset(&mut self) {
        self.error_counts.clear();
    }
}

impl Default for ErrorMetrics {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_app_error_creation() {
        let error = AppError::validation("Invalid input");
        assert_eq!(error.status_code(), StatusCode::BAD_REQUEST);
        assert_eq!(error.error_code(), "VALIDATION_ERROR");
        assert!(!error.should_log_as_error());
    }
    
    #[test]
    fn test_app_error_with_field() {
        let error = AppError::validation_field("Invalid email", "email");
        match error {
            AppError::Validation { field, .. } => {
                assert_eq!(field, Some("email".to_string()));
            }
            _ => panic!("Expected validation error"),
        }
    }
    
    #[test]
    fn test_sensitive_info_detection() {
        let db_error = AppError::database("Connection failed");
        let validation_error = AppError::validation("Invalid input");
        
        assert!(db_error.contains_sensitive_info());
        assert!(!validation_error.contains_sensitive_info());
    }
    
    #[test]
    fn test_client_message_sanitization() {
        let db_error = AppError::database("Connection string: postgres://user:pass@host/db");
        let client_message = db_error.client_message();
        
        assert_eq!(client_message, "A database error occurred");
        assert!(!client_message.contains("postgres://"));
    }
    
    #[test]
    fn test_error_metrics() {
        let mut metrics = ErrorMetrics::new();
        
        metrics.record_error("VALIDATION_ERROR");
        metrics.record_error("VALIDATION_ERROR");
        metrics.record_error("DATABASE_ERROR");
        
        assert_eq!(metrics.get_error_count("VALIDATION_ERROR"), 2);
        assert_eq!(metrics.get_error_count("DATABASE_ERROR"), 1);
        assert_eq!(metrics.get_error_count("UNKNOWN_ERROR"), 0);
    }
    
    #[test]
    fn test_graceful_degradation() {
        assert!(GracefulDegradation::is_service_healthy("database", 3, 5));
        assert!(!GracefulDegradation::is_service_healthy("database", 6, 5));
        
        let fallback: Vec<String> = GracefulDegradation::provide_fallback_data();
        assert!(fallback.is_empty());
    }
}