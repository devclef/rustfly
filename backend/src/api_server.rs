use axum::{
    extract::{Query, State},
    http::{HeaderValue, Method, StatusCode},
    response::Json,
    routing::{get, post},
    Router,
};
use tower_http::services::ServeDir;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;
use tower::ServiceBuilder;
use tower_http::{
    cors::CorsLayer,
    trace::TraceLayer,
    timeout::TimeoutLayer,

    set_header::SetResponseHeaderLayer,
};
use tracing::info;

use crate::{get_health_status, MetricsCollector, metrics_middleware, correlation_id_middleware, security_headers_middleware, input_validation_middleware, rate_limit_middleware, request_size_limit_middleware};
use crate::middleware::MiddlewareRateLimiter;

// Helper functions for parameter validation

fn validate_date_format(date_str: &str) -> bool {
    chrono::NaiveDate::parse_from_str(date_str, "%Y-%m-%d").is_ok()
}

fn validate_currency_code(currency: &str) -> bool {
    currency.len() == 3 && currency.chars().all(|c| c.is_ascii_alphabetic())
}

fn parse_account_ids(account_ids_str: &str) -> Result<Vec<i64>, String> {
    account_ids_str
        .split(',')
        .map(|s| s.trim().parse::<i64>().map_err(|_| format!("Invalid account ID: {}", s)))
        .collect()
}

// Query parameter structures for report endpoints

#[derive(Debug, Deserialize)]
pub struct ReportQuery {
    /// Start date for the report (YYYY-MM-DD format)
    pub start_date: Option<String>,
    /// End date for the report (YYYY-MM-DD format)
    pub end_date: Option<String>,
    /// Comma-separated list of account IDs to include
    pub account_ids: Option<String>,
    /// Base currency for the report (3-letter code)
    pub currency: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct NetWorthQuery {
    #[serde(flatten)]
    pub base: ReportQuery,
    /// Granularity of data points (daily, weekly, monthly)
    pub granularity: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct IncomeExpensesQuery {
    #[serde(flatten)]
    pub base: ReportQuery,
    /// Period for aggregation (daily, weekly, monthly, yearly)
    pub period: Option<String>,
    /// Include trend analysis
    pub include_trends: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct CategoriesQuery {
    #[serde(flatten)]
    pub base: ReportQuery,
    /// Type of breakdown (expenses, income, both)
    pub breakdown_type: Option<String>,
    /// Minimum amount threshold for categories
    pub min_amount: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub struct BalanceHistoryQuery {
    #[serde(flatten)]
    pub base: ReportQuery,
    /// Include balance change analysis
    pub include_changes: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    pub data: T,
    pub success: bool,
    pub message: Option<String>,
}

/// Application state shared across all handlers
#[derive(Clone)]
pub struct AppState {
    // For now, we'll use simple flags to track service availability
    // This will be expanded in subsequent tasks with actual service instances
    pub cache_available: bool,
    pub data_source_available: bool,
    pub metrics: MetricsCollector,
    pub rate_limiter: MiddlewareRateLimiter,
}

impl AppState {
    pub async fn new() -> anyhow::Result<Self> {
        // For now, we'll just track availability without actual connections
        // This will be properly implemented in subsequent tasks
        let cache_available = false; // Will be true when Redis is properly configured
        let data_source_available = false; // Will be true when data sources are configured

        info!("Application state initialized");
        info!("Cache available: {}", cache_available);
        info!("Data source available: {}", data_source_available);

        Ok(AppState {
            cache_available,
            data_source_available,
            metrics: MetricsCollector::new(),
            rate_limiter: MiddlewareRateLimiter::new(1000, 60), // 1000 requests per minute in dev
        })
    }
}

/// Create CORS layer with environment-appropriate settings
fn create_cors_layer() -> anyhow::Result<CorsLayer> {
    let cors = CorsLayer::new();

    if cfg!(debug_assertions) {
        // Development: Allow localhost origins
        Ok(cors
            .allow_origin("http://localhost:3000".parse::<HeaderValue>()?)
            .allow_origin("http://localhost:5173".parse::<HeaderValue>()?) // Vite dev server
            .allow_origin("https://localhost:3000".parse::<HeaderValue>()?)
            .allow_origin("https://localhost:5173".parse::<HeaderValue>()?)
            .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::OPTIONS])
            .allow_headers([
                axum::http::header::CONTENT_TYPE,
                axum::http::header::AUTHORIZATION,
                axum::http::header::ACCEPT,
                "x-requested-with".parse()?,
                "x-session-id".parse()?,
                "x-correlation-id".parse()?,
            ])
            .allow_credentials(true)
            .max_age(Duration::from_secs(3600)))
    } else {
        // Production: More restrictive CORS
        let allowed_origins = std::env::var("CORS_ALLOWED_ORIGINS")
            .unwrap_or_else(|_| "https://firefly-reporting.example.com".to_string());

        let mut cors_layer = cors
            .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE, Method::OPTIONS])
            .allow_headers([
                axum::http::header::CONTENT_TYPE,
                axum::http::header::AUTHORIZATION,
                axum::http::header::ACCEPT,
                "x-requested-with".parse()?,
                "x-session-id".parse()?,
                "x-correlation-id".parse()?,
            ])
            .allow_credentials(true)
            .max_age(Duration::from_secs(86400)); // 24 hours in production

        // Parse and add allowed origins
        for origin in allowed_origins.split(',') {
            let origin = origin.trim();
            if !origin.is_empty() {
                cors_layer = cors_layer.allow_origin(origin.parse::<HeaderValue>()?);
            }
        }

        Ok(cors_layer)
    }
}

/// Create the main application with all routes and middleware
pub async fn create_app() -> anyhow::Result<Router> {
    info!("Initializing application state...");
    let state = AppState::new().await?;

    info!("Setting up routes and middleware...");
    let app = Router::new()
        // API routes
        .nest("/api", api_routes())

        // Health check endpoints
        .route("/health", get(health_check))
        .route("/health/live", get(liveness_check))
        .route("/health/ready", get(readiness_check))

        // Metrics endpoint for Prometheus
        .route("/metrics", get(metrics))

        // Additional monitoring endpoints
        .route("/status", get(system_status))
        .route("/version", get(version_info))
        .route("/connections", get(connection_status))

        // Serve static files from frontend/dist
        .fallback_service(ServeDir::new("frontend/dist").fallback(get(root)))

        // Add middleware layers (order matters - applied in reverse order)
        // Security middleware
        .layer(axum::middleware::from_fn(request_size_limit_middleware))
        .layer(axum::middleware::from_fn_with_state(state.rate_limiter.clone(), rate_limit_middleware))
        .layer(axum::middleware::from_fn(input_validation_middleware))
        .layer(axum::middleware::from_fn(security_headers_middleware))
        // Then observability middleware
        .layer(axum::middleware::from_fn_with_state(state.clone(), metrics_middleware))
        .layer(axum::middleware::from_fn(correlation_id_middleware))
        // Request timeout
        .layer(TimeoutLayer::new(Duration::from_secs(30)))
        // Request tracing
        .layer(TraceLayer::new_for_http())
        // CORS configuration - more restrictive in production
        .layer(create_cors_layer()?)
        // Security headers
        .layer(SetResponseHeaderLayer::overriding(
            axum::http::header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            axum::http::header::X_FRAME_OPTIONS,
            HeaderValue::from_static("DENY"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            axum::http::header::X_XSS_PROTECTION,
            HeaderValue::from_static("1; mode=block"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            axum::http::header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        ))
        .with_state(state);

    info!("Application initialized successfully");
    Ok(app)
}

/// Create API routes with report generation endpoints
fn api_routes() -> Router<AppState> {
    Router::new()
        .route("/status", get(api_status))
        // Report generation endpoints
        .nest("/reports", report_routes())
        // Account management endpoints
        .nest("/accounts", account_routes())
        // Configuration endpoints
        .route("/config", get(get_config).post(update_config).put(update_config))
        .route("/config/connection", get(get_config).post(update_config))
        .route("/config/connection/test", post(test_connection))
        .route("/config/preferences", get(get_user_preferences).post(update_user_preferences))
}

/// Create report-specific routes
fn report_routes() -> Router<AppState> {
    Router::new()
        .route("/networth", get(get_networth_report))
        .route("/income-expenses", get(get_income_expenses_report))
        .route("/categories", get(get_categories_report))
        .route("/balance-history", get(get_balance_history_report))
}

/// Create account management routes
fn account_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_accounts))
        .route("/types", get(get_account_types))
        .route("/selection", get(get_account_selection))
        .route("/selection", post(save_account_selection))
}

/// Root endpoint handler
async fn root() -> Json<Value> {
    Json(json!({
        "message": "Firefly III Reporting Application Backend",
        "version": "0.1.0",
        "status": "running",
        "api_version": "v1",
        "endpoints": {
            "health": "/health",
            "liveness": "/health/live",
            "readiness": "/health/ready",
            "metrics": "/metrics",
            "api": "/api"
        }
    }))
}

/// Basic health check endpoint
async fn health_check() -> Json<Value> {
    Json(get_health_status())
}

/// Kubernetes liveness probe endpoint
async fn liveness_check() -> Result<Json<Value>, StatusCode> {
    // Simple liveness check - if we can respond, we're alive
    Ok(Json(json!({
        "status": "alive",
        "timestamp": chrono::Utc::now().to_rfc3339()
    })))
}

/// Kubernetes readiness probe endpoint
async fn readiness_check(State(state): State<AppState>) -> Result<Json<Value>, StatusCode> {
    // Check if we can connect to dependencies
    let _ready = true;
    let mut checks = Vec::new();

    // Check cache availability
    let cache_check = json!({
        "name": "cache",
        "status": if state.cache_available { "healthy" } else { "not_configured" },
        "message": if state.cache_available {
            "Cache is available and responding"
        } else {
            "Cache not yet configured - will use in-memory fallback"
        },
        "required": false, // Cache is not required for basic functionality
        "last_check": chrono::Utc::now().to_rfc3339()
    });
    checks.push(cache_check);

    // Check data source availability
    let data_source_check = json!({
        "name": "data_source",
        "status": if state.data_source_available { "healthy" } else { "not_configured" },
        "message": if state.data_source_available {
            "Data source is available and responding"
        } else {
            "Data source not yet configured - reports will return placeholder data"
        },
        "required": false, // Data source is not required for API server to be ready
        "last_check": chrono::Utc::now().to_rfc3339()
    });
    checks.push(data_source_check);

    // Check API server itself
    let api_check = json!({
        "name": "api_server",
        "status": "healthy",
        "message": "API server is running and accepting requests",
        "required": true,
        "last_check": chrono::Utc::now().to_rfc3339()
    });
    checks.push(api_check);

    // For now, we consider the service ready even if cache/data source aren't configured
    // This allows the API server to start up and be ready for configuration
    let response = json!({
        "status": "ready",
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "checks": checks,
        "message": "API server is ready to accept requests",
        "ready_for_traffic": true,
        "configuration_required": !state.cache_available || !state.data_source_available
    });

    Ok(Json(response))
}

/// Prometheus metrics endpoint
async fn metrics(State(state): State<AppState>) -> impl axum::response::IntoResponse {
    let metrics_text = state.metrics.generate_prometheus_metrics(
        state.cache_available,
        state.data_source_available,
    );

    (
        [("content-type", "text/plain; version=0.0.4; charset=utf-8")],
        metrics_text,
    )
}

/// API status endpoint
async fn api_status() -> Json<ApiResponse<Value>> {
    Json(ApiResponse {
        success: true,
        message: Some("API status retrieved".to_string()),
        data: json!({
            "api_version": "v1",
            "status": "operational",
            "available_endpoints": {
                "reports": {
                    "networth": "/api/reports/networth",
                    "income-expenses": "/api/reports/income-expenses",
                    "categories": "/api/reports/categories",
                    "balance-history": "/api/reports/balance-history"
                },
                "accounts": "/api/accounts",
                "config": "/api/config"
            }
        }),
    })
}

// Report generation endpoint handlers

/// Get net worth report
///
/// Query parameters:
/// - start_date: Start date in YYYY-MM-DD format
/// - end_date: End date in YYYY-MM-DD format
/// - account_ids: Comma-separated list of account IDs
/// - currency: 3-letter currency code (default: USD)
/// - granularity: Data point granularity (daily, weekly, monthly)
async fn get_networth_report(
    State(_state): State<AppState>,
    Query(params): Query<NetWorthQuery>,
) -> Result<Json<ApiResponse<Value>>, StatusCode> {
    // Validate query parameters
    if let Some(ref start_date) = params.base.start_date {
        if !validate_date_format(start_date) {
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    if let Some(ref end_date) = params.base.end_date {
        if !validate_date_format(end_date) {
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    if let Some(ref currency) = params.base.currency {
        if !validate_currency_code(currency) {
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    if let Some(ref account_ids_str) = params.base.account_ids {
        if parse_account_ids(account_ids_str).is_err() {
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    // For now, return a placeholder response that acknowledges the query parameters
    // This will be implemented with actual data source integration in future tasks
    Ok(Json(ApiResponse {
        success: true,
        message: Some("Net worth report generation will be implemented when data sources are configured".to_string()),
        data: json!({
            "report_type": "networth",
            "request_parameters": {
                "start_date": params.base.start_date,
                "end_date": params.base.end_date,
                "account_ids": params.base.account_ids,
                "currency": params.base.currency.unwrap_or_else(|| "USD".to_string()),
                "granularity": params.granularity.unwrap_or_else(|| "monthly".to_string())
            },
            "placeholder_data": {
                "currency": "USD",
                "data_points": [
                    {
                        "date": "2024-01-01",
                        "value": 10000.00,
                        "account_breakdown": {
                            "1": 5000.00,
                            "2": 3000.00,
                            "3": 2000.00
                        }
                    },
                    {
                        "date": "2024-02-01",
                        "value": 10500.00,
                        "account_breakdown": {
                            "1": 5200.00,
                            "2": 3100.00,
                            "3": 2200.00
                        }
                    }
                ]
            }
        }),
    }))
}

/// Get income vs expenses report
///
/// Query parameters:
/// - start_date: Start date in YYYY-MM-DD format
/// - end_date: End date in YYYY-MM-DD format
/// - account_ids: Comma-separated list of account IDs
/// - currency: 3-letter currency code (default: USD)
/// - period: Aggregation period (daily, weekly, monthly, yearly)
/// - include_trends: Include trend analysis (default: true)
async fn get_income_expenses_report(
    State(_state): State<AppState>,
    Query(params): Query<IncomeExpensesQuery>,
) -> Result<Json<ApiResponse<Value>>, StatusCode> {
    Ok(Json(ApiResponse {
        success: true,
        message: Some("Income vs expenses report generation will be implemented when data sources are configured".to_string()),
        data: json!({
            "report_type": "income_expenses",
            "request_parameters": {
                "start_date": params.base.start_date,
                "end_date": params.base.end_date,
                "account_ids": params.base.account_ids,
                "currency": params.base.currency.unwrap_or_else(|| "USD".to_string()),
                "period": params.period.unwrap_or_else(|| "monthly".to_string()),
                "include_trends": params.include_trends.unwrap_or(true)
            },
            "placeholder_data": {
                "currency": "USD",
                "period": "monthly",
                "data_points": [
                    {
                        "date": "2024-01-01",
                        "income": 5000.00,
                        "expenses": 3500.00,
                        "net": 1500.00
                    },
                    {
                        "date": "2024-02-01",
                        "income": 5200.00,
                        "expenses": 3600.00,
                        "net": 1600.00
                    }
                ],
                "trend_analysis": {
                    "income_trend": "increasing",
                    "expense_trend": "stable",
                    "net_trend": "increasing"
                }
            }
        }),
    }))
}

/// Get category breakdown report
///
/// Query parameters:
/// - start_date: Start date in YYYY-MM-DD format
/// - end_date: End date in YYYY-MM-DD format
/// - account_ids: Comma-separated list of account IDs
/// - currency: 3-letter currency code (default: USD)
/// - breakdown_type: Type of breakdown (expenses, income, both)
/// - min_amount: Minimum amount threshold for categories
async fn get_categories_report(
    State(_state): State<AppState>,
    Query(params): Query<CategoriesQuery>,
) -> Result<Json<ApiResponse<Value>>, StatusCode> {
    Ok(Json(ApiResponse {
        success: true,
        message: Some("Category breakdown report generation will be implemented when data sources are configured".to_string()),
        data: json!({
            "report_type": "categories",
            "request_parameters": {
                "start_date": params.base.start_date,
                "end_date": params.base.end_date,
                "account_ids": params.base.account_ids,
                "currency": params.base.currency.unwrap_or_else(|| "USD".to_string()),
                "breakdown_type": params.breakdown_type.unwrap_or_else(|| "expenses".to_string()),
                "min_amount": params.min_amount.unwrap_or(0.0)
            },
            "placeholder_data": {
                "currency": "USD",
                "breakdown_type": "expenses",
                "categories": [
                    {
                        "name": "Food & Dining",
                        "amount": 800.00,
                        "percentage": 22.86,
                        "transaction_count": 45
                    },
                    {
                        "name": "Transportation",
                        "amount": 600.00,
                        "percentage": 17.14,
                        "transaction_count": 12
                    },
                    {
                        "name": "Shopping",
                        "amount": 500.00,
                        "percentage": 14.29,
                        "transaction_count": 23
                    },
                    {
                        "name": "Utilities",
                        "amount": 400.00,
                        "percentage": 11.43,
                        "transaction_count": 8
                    }
                ],
                "total_amount": 3500.00,
                "total_transactions": 88
            }
        }),
    }))
}

/// Get balance history report
///
/// Query parameters:
/// - start_date: Start date in YYYY-MM-DD format
/// - end_date: End date in YYYY-MM-DD format
/// - account_ids: Comma-separated list of account IDs
/// - currency: 3-letter currency code (default: USD)
/// - include_changes: Include balance change analysis (default: true)
async fn get_balance_history_report(
    State(_state): State<AppState>,
    Query(params): Query<BalanceHistoryQuery>,
) -> Result<Json<ApiResponse<Value>>, StatusCode> {
    Ok(Json(ApiResponse {
        success: true,
        message: Some("Balance history report generation will be implemented when data sources are configured".to_string()),
        data: json!({
            "report_type": "balance_history",
            "request_parameters": {
                "start_date": params.base.start_date,
                "end_date": params.base.end_date,
                "account_ids": params.base.account_ids,
                "currency": params.base.currency.unwrap_or_else(|| "USD".to_string()),
                "include_changes": params.include_changes.unwrap_or(true)
            },
            "placeholder_data": {
                "currency": "USD",
                "accounts": [
                    {
                        "account_id": 1,
                        "account_name": "Checking Account",
                        "history": [
                            {
                                "date": "2024-01-01",
                                "balance": 5000.00,
                                "change": 0.00
                            },
                            {
                                "date": "2024-01-15",
                                "balance": 4800.00,
                                "change": -200.00
                            },
                            {
                                "date": "2024-02-01",
                                "balance": 5200.00,
                                "change": 400.00
                            }
                        ]
                    },
                    {
                        "account_id": 2,
                        "account_name": "Savings Account",
                        "history": [
                            {
                                "date": "2024-01-01",
                                "balance": 3000.00,
                                "change": 0.00
                            },
                            {
                                "date": "2024-01-15",
                                "balance": 3050.00,
                                "change": 50.00
                            },
                            {
                                "date": "2024-02-01",
                                "balance": 3100.00,
                                "change": 50.00
                            }
                        ]
                    }
                ]
            }
        }),
    }))
}


// Account management endpoint handlers

/// Get all accounts
///
/// Query parameters:
/// - include_inactive: Include inactive accounts (default: false)
/// - account_type: Filter by account type (asset, liability, etc.)
async fn get_accounts(
    State(_state): State<AppState>,
    Query(_params): Query<AccountQuery>,
) -> Result<Json<ApiResponse<Vec<Value>>>, StatusCode> {
    let accounts = vec![
        json!({
            "id": 1,
            "name": "Checking Account",
            "account_type": "asset",
            "currency_code": "USD",
            "current_balance": 5000.00,
            "include_net_worth": true,
            "active": true
        }),
        json!({
            "id": 2,
            "name": "Savings Account",
            "account_type": "asset",
            "currency_code": "USD",
            "current_balance": 3000.00,
            "include_net_worth": true,
            "active": true
        }),
        json!({
            "id": 3,
            "name": "Credit Card",
            "account_type": "liability",
            "currency_code": "USD",
            "current_balance": -2000.00,
            "include_net_worth": true,
            "active": true
        }),
    ];

    Ok(Json(ApiResponse {
        success: true,
        message: Some("Account listing (simulated)".to_string()),
        data: accounts,
    }))
}

/// Get account types
async fn get_account_types(State(_state): State<AppState>) -> Json<ApiResponse<Value>> {
    Json(ApiResponse {
        success: true,
        message: None,
        data: json!({
            "account_types": [
                {
                    "type": "asset",
                    "description": "Asset accounts (checking, savings, investments)",
                    "include_in_net_worth": true
                },
                {
                    "type": "liability",
                    "description": "Liability accounts (credit cards, loans)",
                    "include_in_net_worth": true
                },
                {
                    "type": "expense",
                    "description": "Expense accounts",
                    "include_in_net_worth": false
                },
                {
                    "type": "revenue",
                    "description": "Revenue/income accounts",
                    "include_in_net_worth": false
                }
            ]
        }),
    })
}

/// Get saved account selection
async fn get_account_selection(State(_state): State<AppState>) -> Result<Json<ApiResponse<Value>>, StatusCode> {
    Ok(Json(ApiResponse {
        success: true,
        message: Some("Account selection retrieval will be implemented when persistence is configured".to_string()),
        data: json!({
            "selected_account_ids": [1, 2, 3],
            "last_updated": "2024-01-15T10:30:00Z"
        }),
    }))
}

/// Save account selection
async fn save_account_selection(
    State(_state): State<AppState>,
    Json(payload): Json<AccountSelectionPayload>,
) -> Result<Json<ApiResponse<Value>>, StatusCode> {
    // Validate account IDs
    if payload.account_ids.is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }

    for &id in &payload.account_ids {
        if id <= 0 {
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    Ok(Json(ApiResponse {
        success: true,
        message: Some("Account selection saving will be implemented when persistence is configured".to_string()),
        data: json!({
            "account_ids": payload.account_ids,
            "timestamp": chrono::Utc::now().to_rfc3339()
        }),
    }))
}

// Configuration endpoint handlers

/// Get current configuration
async fn get_config(State(_state): State<AppState>) -> Json<ApiResponse<Value>> {
    Json(ApiResponse {
        success: true,
        message: Some("Configuration retrieved".to_string()),
        data: json!({
            "selectedAccounts": [1, 2, 3],
            "baseCurrency": "USD",
            "defaultDateRange": {
                "start": "2024-01-01",
                "end": "2024-12-31"
            },
            "database": {
                "configured": false,
                "connection_type": "postgresql",
                "host": "",
                "port": 5432,
                "database": "",
                "username": "",
                "password": ""
            },
            "api": {
                "configured": false,
                "base_url": "",
                "access_token": ""
            },
            "preferred_source": "api",
            "cache": {
                "enabled": false,
                "provider": "redis"
            }
        }),
    })
}

/// Update configuration
async fn update_config(
    State(_state): State<AppState>,
    Json(payload): Json<ConfigPayload>,
) -> Result<Json<ApiResponse<Value>>, StatusCode> {
    // Basic validation
    if let Some(ref currency) = payload.default_currency {
        if !validate_currency_code(currency) {
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    if let Some(ref currency) = payload.base_currency {
        if !validate_currency_code(currency) {
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    Ok(Json(ApiResponse {
        success: true,
        message: Some("Configuration update (simulated)".to_string()),
        data: json!({
            "received_data": payload
        }),
    }))
}

/// Test connection to Firefly III
async fn test_connection(
    State(_state): State<AppState>,
    Json(payload): Json<ConnectionTestPayload>,
) -> Result<Json<ApiResponse<Value>>, StatusCode> {
    // Validate connection type
    if payload.preferred_source != "database" && payload.preferred_source != "api" {
        return Err(StatusCode::BAD_REQUEST);
    }

    let now = chrono::Utc::now().to_rfc3339();

    // Construct a response that matches ConnectionStatus expected by frontend
    let connection_status = json!({
        "database": {
            "connected": false,
            "error": "Database connection testing not yet implemented",
            "last_tested": now
        },
        "api": {
            "connected": false,
            "error": "API connection testing not yet implemented",
            "last_tested": now
        }
    });

    Ok(Json(ApiResponse {
        success: true,
        message: Some("Connection test completed (with simulated results)".to_string()),
        data: connection_status,
    }))
}

/// Get user preferences
async fn get_user_preferences(State(_state): State<AppState>) -> Json<ApiResponse<Value>> {
    Json(ApiResponse {
        success: true,
        message: Some("User preferences retrieval will be implemented when persistence is configured".to_string()),
        data: json!({
            "theme": "light",
            "default_currency": "USD",
            "date_format": "YYYY-MM-DD",
            "chart_colors": ["#3b82f6", "#10b981", "#f59e0b", "#ef4444"],
            "default_account_selection": [1, 2, 3]
        }),
    })
}

/// Update user preferences
async fn update_user_preferences(
    State(_state): State<AppState>,
    Json(payload): Json<UserPreferencesPayload>,
) -> Result<Json<ApiResponse<Value>>, StatusCode> {
    // Validate currency if provided
    if let Some(ref currency) = payload.default_currency {
        if !validate_currency_code(currency) {
            return Err(StatusCode::BAD_REQUEST);
        }
    }

    Ok(Json(ApiResponse {
        success: true,
        message: Some("User preferences update will be implemented when persistence is configured".to_string()),
        data: json!({
            "received_data": payload
        }),
    }))
}

// Query and payload structures for account and config endpoints

#[derive(Debug, Deserialize)]
pub struct AccountQuery {
    pub include_inactive: Option<bool>,
    pub account_type: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AccountSelectionPayload {
    pub account_ids: Vec<i64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ConfigPayload {
    pub database_url: Option<String>,
    pub api_url: Option<String>,
    pub api_token: Option<String>,
    pub default_currency: Option<String>,
    pub cache_enabled: Option<bool>,
    // Add support for nested structures from frontend ConnectionConfig
    pub database: Option<DatabaseConnectionConfig>,
    pub api: Option<ApiConnectionConfig>,
    pub preferred_source: Option<String>,
    // Add support for account selection from Accounts page
    #[serde(rename = "selectedAccounts")]
    pub selected_accounts: Option<Vec<i64>>,
    #[serde(rename = "baseCurrency")]
    pub base_currency: Option<String>,
    #[serde(rename = "defaultDateRange")]
    pub default_date_range: Option<Value>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DatabaseConnectionConfig {
    pub host: Option<String>,
    pub port: Option<u16>,
    pub database: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,
    pub ssl_mode: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ApiConnectionConfig {
    pub base_url: Option<String>,
    pub access_token: Option<String>,
    pub timeout: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct ConnectionTestPayload {
    pub preferred_source: String,
    pub database: Option<DatabaseConnectionConfig>,
    pub api: Option<ApiConnectionConfig>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UserPreferencesPayload {
    pub theme: Option<String>,
    pub default_currency: Option<String>,
    pub date_format: Option<String>,
    pub chart_colors: Option<Vec<String>>,
    pub default_account_selection: Option<Vec<i64>>,
}

// Additional monitoring endpoint handlers

/// System status endpoint with comprehensive health information
async fn system_status(State(state): State<AppState>) -> Json<Value> {
    let uptime = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();

    Json(json!({
        "application": {
            "name": "Firefly III Reporting Application",
            "version": "0.1.0",
            "build": "dev",
            "uptime_seconds": uptime.as_secs(),
            "uptime_human": format_duration(uptime)
        },
        "system": {
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "timezone": "UTC",
            "rust_version": "unknown",
            "target": "unknown"
        },
        "services": {
            "cache": {
                "available": state.cache_available,
                "status": if state.cache_available { "healthy" } else { "not_configured" }
            },
            "data_source": {
                "available": state.data_source_available,
                "status": if state.data_source_available { "healthy" } else { "not_configured" }
            }
        },
        "endpoints": {
            "health_checks": {
                "liveness": "/health/live",
                "readiness": "/health/ready"
            },
            "monitoring": {
                "metrics": "/metrics",
                "status": "/status",
                "version": "/version"
            },
            "api": {
                "reports": "/api/reports/*",
                "accounts": "/api/accounts",
                "config": "/api/config"
            }
        }
    }))
}

/// Version information endpoint
async fn version_info() -> Json<Value> {
    Json(json!({
        "application": {
            "name": "firefly-reporting-backend",
            "version": "0.1.0",
            "build_date": "unknown",
            "git_commit": "unknown",
            "git_branch": "unknown"
        },
        "runtime": {
            "rust_version": "unknown",
            "target_triple": "unknown",
            "profile": if cfg!(debug_assertions) { "debug" } else { "release" }
        },
        "dependencies": {
            "axum": "0.7",
            "tokio": "1.0",
            "serde": "1.0",
            "chrono": "0.4"
        }
    }))
}

// Helper function to format duration in human-readable format
fn format_duration(duration: std::time::Duration) -> String {
    let total_seconds = duration.as_secs();
    let days = total_seconds / 86400;
    let hours = (total_seconds % 86400) / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;

    if days > 0 {
        format!("{}d {}h {}m {}s", days, hours, minutes, seconds)
    } else if hours > 0 {
        format!("{}h {}m {}s", hours, minutes, seconds)
    } else if minutes > 0 {
        format!("{}m {}s", minutes, seconds)
    } else {
        format!("{}s", seconds)
    }
}

/// Connection status monitoring endpoint
async fn connection_status(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "connections": {
            "cache": {
                "type": "redis",
                "status": if state.cache_available { "connected" } else { "not_configured" },
                "url": "redis://localhost:6379", // This would come from config in real implementation
                "last_check": chrono::Utc::now().to_rfc3339(),
                "error": if !state.cache_available { Some("Connection not established") } else { None }
            },
            "database": {
                "type": "postgresql", // This would be dynamic based on config
                "status": "not_configured",
                "url": "not_configured",
                "last_check": chrono::Utc::now().to_rfc3339(),
                "error": "Database connection not yet configured"
            },
            "firefly_api": {
                "type": "rest_api",
                "status": "not_configured",
                "url": "not_configured",
                "last_check": chrono::Utc::now().to_rfc3339(),
                "error": "Firefly III API connection not yet configured"
            }
        },
        "summary": {
            "total_connections": 3,
            "healthy_connections": if state.cache_available { 1 } else { 0 },
            "failed_connections": 0,
            "not_configured": if state.cache_available { 2 } else { 3 }
        },
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}
