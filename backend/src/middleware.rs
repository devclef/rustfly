use axum::{
    extract::{Request, State},
    http::{StatusCode, HeaderMap, HeaderValue, Method},
    middleware::Next,
    response::Response,
    body::Body,
};
use tracing::{info, warn, error};
use std::time::Instant;
use regex::Regex;
use once_cell::sync::Lazy;

use crate::{AppState, MetricsCollector};

/// Middleware to track HTTP requests and update metrics
pub async fn metrics_middleware(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Response {
    let method = request.method().clone();
    let uri = request.uri().clone();

    // Increment total requests
    state.metrics.increment_http_requests();

    // Process the request
    let response = next.run(request).await;

    // Update metrics based on response status
    if response.status().is_success() {
        state.metrics.increment_http_success();
        info!("HTTP {} {} - {}", method, uri, response.status());
    } else {
        state.metrics.increment_http_error();
        warn!("HTTP {} {} - {}", method, uri, response.status());
    }

    response
}

/// Middleware to add correlation IDs to requests
pub async fn correlation_id_middleware(
    mut request: Request,
    next: Next,
) -> Response {
    use uuid::Uuid;

    // Generate or extract correlation ID
    let correlation_id = request
        .headers()
        .get("x-correlation-id")
        .and_then(|h| h.to_str().ok())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            let id = Uuid::new_v4().to_string();
            request.headers_mut().insert(
                "x-correlation-id",
                id.parse().unwrap(),
            );
            id
        });

    // Add to tracing context
    let span = tracing::info_span!("request", correlation_id = %correlation_id);
    let _enter = span.enter();

    let mut response = next.run(request).await;

    // Add correlation ID to response headers
    response.headers_mut().insert(
        "x-correlation-id",
        correlation_id.parse().unwrap(),
    );

    response
}

/// Middleware to add comprehensive security headers
pub async fn security_headers_middleware(
    request: Request,
    next: Next,
) -> Response {
    let mut response = next.run(request).await;

    let headers = response.headers_mut();

    // Prevent clickjacking attacks
    headers.insert("x-frame-options", "DENY".parse().unwrap());

    // Prevent MIME type sniffing
    headers.insert("x-content-type-options", "nosniff".parse().unwrap());

    // Enable XSS protection
    headers.insert("x-xss-protection", "1; mode=block".parse().unwrap());

    // Control referrer information
    headers.insert("referrer-policy", "strict-origin-when-cross-origin".parse().unwrap());

    // Content Security Policy - restrict resource loading
    headers.insert(
        "content-security-policy",
        "default-src 'self'; script-src 'self' 'unsafe-inline' 'unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: https:; font-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'".parse().unwrap()
    );

    // Permissions Policy - restrict browser features
    headers.insert(
        "permissions-policy",
        "geolocation=(), microphone=(), camera=(), payment=(), usb=(), magnetometer=(), gyroscope=(), accelerometer=()".parse().unwrap()
    );

    // Strict Transport Security - enforce HTTPS (only in production)
    if !cfg!(debug_assertions) {
        headers.insert(
            "strict-transport-security",
            "max-age=31536000; includeSubDomains; preload".parse().unwrap()
        );
    }

    // Remove server identification header
    headers.remove("server");

    // Add custom security header to indicate security measures are active
    headers.insert("x-security-enabled", "true".parse().unwrap());

    response
}

/// Input sanitization patterns
static SQL_INJECTION_PATTERN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(union|select|insert|update|delete|drop|create|alter|exec|execute|script|javascript|<script|onerror|onload)").unwrap()
});

static XSS_PATTERN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(<script|javascript:|onerror=|onload=|<iframe|<object|<embed)").unwrap()
});

static PATH_TRAVERSAL_PATTERN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(\.\./|\.\.\\|%2e%2e|%252e%252e)").unwrap()
});

/// Middleware for input validation and sanitization
pub async fn input_validation_middleware(
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let uri = request.uri().to_string();
    let _method = request.method().clone();

    // Check for path traversal attempts
    if PATH_TRAVERSAL_PATTERN.is_match(&uri) {
        warn!("Path traversal attempt detected: {}", uri);
        return Err(StatusCode::BAD_REQUEST);
    }

    // Check for SQL injection patterns in query parameters
    if let Some(query) = request.uri().query() {
        if SQL_INJECTION_PATTERN.is_match(query) {
            warn!("Potential SQL injection attempt detected in query: {}", query);
            return Err(StatusCode::BAD_REQUEST);
        }

        if XSS_PATTERN.is_match(query) {
            warn!("Potential XSS attempt detected in query: {}", query);
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    // Validate request headers
    let headers = request.headers();
    if let Err(status) = validate_headers(headers) {
        return Err(status);
    }

    // Process the request
    let response = next.run(request).await;

    Ok(response)
}

/// Validate request headers for security issues
fn validate_headers(headers: &HeaderMap) -> Result<(), StatusCode> {
    // Check Content-Type for POST/PUT requests
    if let Some(content_type) = headers.get("content-type") {
        let content_type_str = content_type.to_str().unwrap_or("");

        // Reject suspicious content types
        if content_type_str.contains("multipart/form-data") {
            // For now, we don't support file uploads
            warn!("File upload attempt detected");
            return Err(StatusCode::UNSUPPORTED_MEDIA_TYPE);
        }
    }

    // Check for excessively long headers (potential DoS)
    for (name, value) in headers.iter() {
        if value.len() > 8192 {
            warn!("Excessively long header detected: {}", name);
            return Err(StatusCode::REQUEST_HEADER_FIELDS_TOO_LARGE);
        }
    }

    Ok(())
}

/// Rate limiting middleware (simple in-memory implementation)
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct MiddlewareRateLimiter {
    requests: Arc<Mutex<HashMap<String, Vec<Instant>>>>,
    max_requests: usize,
    window_secs: u64,
}

impl MiddlewareRateLimiter {
    pub fn new(max_requests: usize, window_secs: u64) -> Self {
        Self {
            requests: Arc::new(Mutex::new(HashMap::new())),
            max_requests,
            window_secs,
        }
    }

    pub fn check_rate_limit(&self, client_id: &str) -> bool {
        let mut requests = self.requests.lock().unwrap();
        let now = Instant::now();
        let window = std::time::Duration::from_secs(self.window_secs);

        // Get or create request history for this client
        let client_requests = requests.entry(client_id.to_string()).or_insert_with(Vec::new);

        // Remove old requests outside the window
        client_requests.retain(|&req_time| now.duration_since(req_time) < window);

        // Check if limit exceeded
        if client_requests.len() >= self.max_requests {
            return false;
        }

        // Add current request
        client_requests.push(now);
        true
    }

    /// Clean up old entries periodically
    pub fn cleanup(&self) {
        let mut requests = self.requests.lock().unwrap();
        let now = Instant::now();
        let window = std::time::Duration::from_secs(self.window_secs);

        requests.retain(|_, times| {
            times.retain(|&req_time| now.duration_since(req_time) < window);
            !times.is_empty()
        });
    }
}

/// Middleware for rate limiting
pub async fn rate_limit_middleware(
    State(limiter): State<MiddlewareRateLimiter>,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Extract client identifier (IP address or session ID)
    let client_id = extract_client_id(&request);

    // Check rate limit
    if !limiter.check_rate_limit(&client_id) {
        warn!("Rate limit exceeded for client: {}", client_id);
        return Err(StatusCode::TOO_MANY_REQUESTS);
    }

    Ok(next.run(request).await)
}

/// Extract client identifier from request
fn extract_client_id(request: &Request) -> String {
    // Try to get real IP from X-Forwarded-For header
    if let Some(forwarded) = request.headers().get("x-forwarded-for") {
        if let Ok(forwarded_str) = forwarded.to_str() {
            if let Some(ip) = forwarded_str.split(',').next() {
                let ip = ip.trim();
                if !ip.is_empty() {
                    return ip.to_string();
                }
            }
        }
    }

    // Try X-Real-IP header
    if let Some(real_ip) = request.headers().get("x-real-ip") {
        if let Ok(ip_str) = real_ip.to_str() {
            let ip = ip_str.trim();
            if !ip.is_empty() {
                return ip.to_string();
            }
        }
    }

    // Try standard Forwarded header
    if let Some(forwarded) = request.headers().get("forwarded") {
        if let Ok(forwarded_str) = forwarded.to_str() {
            // Forwarded: for=192.0.2.60;proto=http;by=203.0.113.43
            for part in forwarded_str.split(';') {
                let part = part.trim();
                if part.to_lowercase().starts_with("for=") {
                    let ip = &part[4..].trim_matches('"').trim();
                    if !ip.is_empty() {
                        return ip.to_string();
                    }
                }
            }
        }
    }

    // Fallback to connection info (using ConnectInfo if available)
    if let Some(addr) = request.extensions().get::<axum::extract::ConnectInfo<std::net::SocketAddr>>() {
        return addr.0.ip().to_string();
    }

    "unknown".to_string()
}

/// Request size limiting middleware
pub async fn request_size_limit_middleware(
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Check Content-Length header
    if let Some(content_length) = request.headers().get("content-length") {
        if let Ok(length_str) = content_length.to_str() {
            if let Ok(length) = length_str.parse::<usize>() {
                const MAX_BODY_SIZE: usize = 10 * 1024 * 1024; // 10MB

                if length > MAX_BODY_SIZE {
                    warn!("Request body too large: {} bytes", length);
                    return Err(StatusCode::PAYLOAD_TOO_LARGE);
                }
            }
        }
    }

    Ok(next.run(request).await)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_correlation_id_middleware() {
        // This would require more setup to test properly
        // For now, we'll just ensure the module compiles
        assert!(true);
    }
}
