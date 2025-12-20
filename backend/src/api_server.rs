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
use std::sync::Arc;
use std::collections::HashMap;
use tower_http::{
    cors::CorsLayer,
    trace::TraceLayer,
    timeout::TimeoutLayer,

    set_header::SetResponseHeaderLayer,
};
use tracing::{info, error, warn};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use shared::Account;

use crate::{get_health_status, MetricsCollector, metrics_middleware, correlation_id_middleware, security_headers_middleware, input_validation_middleware, rate_limit_middleware, request_size_limit_middleware};
use crate::middleware::MiddlewareRateLimiter;
use crate::config::service::ConfigService;
use crate::data_source::{DataSource, ApiDataSource, DatabaseDataSource, FallbackDataSource, DataSourceConfig};
use crate::api::client::{FireflyApiClient, FireflyApiConfig};
use crate::api::auth::ApiAuth;
use crate::api::RetryConfig;
use crate::database::{DatabasePool, DatabaseConfig as DbConnConfig};
use crate::cache::{CacheManager, RedisCacheConfig, CacheManagerConfig};

// Helper functions for parameter validation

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
    #[serde(alias = "accounts")]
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
    pub config_service: ConfigService,
    pub data_source: Arc<dyn DataSource>,
    pub cache_manager: Arc<CacheManager>,
    pub metrics: MetricsCollector,
    pub rate_limiter: MiddlewareRateLimiter,
}

impl AppState {
    pub async fn new() -> anyhow::Result<Self> {
        info!("Initializing application state...");

        // 1. Initialize Configuration Service
        let config_service = ConfigService::new().await?;
        let config_manager = config_service.config_manager().await;
        let app_config = config_manager.get_config().clone();
        drop(config_manager); // Release the lock

        // 2. Initialize Cache Manager
        let redis_config = RedisCacheConfig {
            url: app_config.cache.url.clone(),
            ..Default::default()
        };
        let cache_config = CacheManagerConfig {
            enable_cache: app_config.cache.enabled,
            account_data_ttl: Duration::from_secs(app_config.cache.default_ttl),
            ..Default::default()
        };

        let cache_manager = Arc::new(CacheManager::new_with_redis(redis_config, cache_config)?);

        // 3. Initialize Data Sources
        let ds_config = DataSourceConfig {
            enable_caching: app_config.cache.enabled,
            cache_ttl_seconds: app_config.cache.default_ttl,
            ..Default::default()
        };

        // API Data Source
        let api_auth = ApiAuth::new(
            app_config.api.token.clone().unwrap_or_default(),
            app_config.api.base_url.clone().unwrap_or_default(),
        );
        let firefly_api_config = FireflyApiConfig {
            auth: api_auth,
            retry_config: RetryConfig::default(),
            rate_limit_per_minute: 60,
            timeout_seconds: app_config.api.timeout,
        };
        let _api_client = FireflyApiClient::new(firefly_api_config.clone())?;
        let api_source = Arc::new(ApiDataSource::new(firefly_api_config, ds_config.clone())?);

        // Database Data Source
        let db_conn_config = DbConnConfig {
            url: app_config.database.url.clone().unwrap_or_default(),
            max_connections: app_config.database.max_connections,
            connect_timeout: Duration::from_secs(app_config.database.connection_timeout),
            ..Default::default()
        };

        // We try to initialize the DB pool, but it might fail if URL is invalid/empty
        let db_source: Arc<dyn DataSource> = if !db_conn_config.url.is_empty() {
            match DatabasePool::new(db_conn_config).await {
                Ok(pool) => Arc::new(DatabaseDataSource::new(pool, ds_config.clone())),
                Err(e) => {
                    warn!("Failed to initialize database pool: {}. Using API only.", e);
                    api_source.clone()
                }
            }
        } else {
            api_source.clone()
        };

        // 4. Create Fallback Data Source
        // If preferred is database, use db -> api fallback. Otherwise api -> db fallback.
        let primary_source: Arc<dyn DataSource> = if app_config.database.enabled && !app_config.database.url.as_ref().map_or(true, |u| u.is_empty()) {
            Arc::new(FallbackDataSource::new(db_source.clone(), api_source.clone(), ds_config))
        } else {
            api_source
        };

        info!("Application services initialized");
        info!("Cache enabled: {}", app_config.cache.enabled);
        info!("API configured: {}", app_config.api.base_url.is_some() && app_config.api.token.is_some());
        info!("Database configured: {}", app_config.database.url.is_some());

        Ok(AppState {
            config_service,
            data_source: primary_source,
            cache_manager,
            metrics: MetricsCollector::new(),
            rate_limiter: MiddlewareRateLimiter::new(1000, 60),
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
    let mut checks = Vec::new();

    // Check cache availability
    let cache_status = state.cache_manager.test_connection().await;
    let cache_check = json!({
        "name": "cache",
        "status": if cache_status.is_ok() { "healthy" } else { "unhealthy" },
        "message": if let Err(e) = cache_status { e.to_string() } else { "Cache is available and responding".to_string() },
        "required": false,
        "last_check": chrono::Utc::now().to_rfc3339()
    });
    checks.push(cache_check);

    // Check data source availability
    let ds_available = state.data_source.is_available().await;
    let data_source_check = json!({
        "name": "data_source",
        "status": if ds_available { "healthy" } else { "unhealthy" },
        "message": if ds_available {
            "Data source is available and responding"
        } else {
            "Data source not responding or not configured"
        },
        "required": true,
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

    let all_ready = ds_available;

    let response = json!({
        "status": if all_ready { "ready" } else { "not_ready" },
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "checks": checks,
        "message": if all_ready { "API server is ready" } else { "API server is not fully ready" },
        "ready_for_traffic": all_ready,
    });

    Ok(Json(response))
}

/// Prometheus metrics endpoint
async fn metrics(State(state): State<AppState>) -> impl axum::response::IntoResponse {
    let cache_status = state.cache_manager.test_connection().await.is_ok();
    let ds_status = state.data_source.is_available().await;

    let metrics_text = state.metrics.generate_prometheus_metrics(
        cache_status,
        ds_status,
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
    State(state): State<AppState>,
    Query(params): Query<NetWorthQuery>,
) -> Result<Json<ApiResponse<Value>>, StatusCode> {
    // Validate query parameters
    let start_date = if let Some(ref d) = params.base.start_date {
        NaiveDate::parse_from_str(d, "%Y-%m-%d").map_err(|_| StatusCode::BAD_REQUEST)?
    } else {
        chrono::Utc::now().date_naive() - chrono::Duration::days(365)
    };

    let end_date = if let Some(ref d) = params.base.end_date {
        NaiveDate::parse_from_str(d, "%Y-%m-%d").map_err(|_| StatusCode::BAD_REQUEST)?
    } else {
        chrono::Utc::now().date_naive()
    };

    let currency = params.base.currency.clone().unwrap_or_else(|| "USD".to_string());

    let account_ids = if let Some(ref ids_str) = params.base.account_ids {
        parse_account_ids(ids_str).map_err(|_| StatusCode::BAD_REQUEST)?
    } else {
        Vec::new()
    };

    state.metrics.increment_report_generation();

    // Use placeholder if no accounts selected or not configured
    if account_ids.is_empty() {
        return Ok(Json(ApiResponse {
            success: true,
            message: Some("Please select accounts for the report".to_string()),
            data: json!({
                "report_type": "networth",
                "request_parameters": {
                    "start_date": start_date,
                    "end_date": end_date,
                    "account_ids": account_ids,
                    "currency": currency,
                },
                "data_points": []
            }),
        }));
    }

    // Attempt to get real data points (simplified for now)
    let mut data_points = Vec::new();
    let balances = state.data_source.get_account_balances_at_date(&account_ids, end_date).await
        .map_err(|e| {
            error!("Failed to fetch balances: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let total_value: Decimal = balances.iter().map(|(_, b)| b).sum();
    let account_breakdown: HashMap<i64, Decimal> = balances.into_iter().collect();

    data_points.push(json!({
        "date": end_date.to_string(),
        "value": total_value,
        "account_breakdown": account_breakdown,
        "currency_code": currency
    }));

    Ok(Json(ApiResponse {
        success: true,
        message: Some("Net worth report generated".to_string()),
        data: json!({
            "report_type": "networth",
            "request_parameters": {
                "start_date": start_date,
                "end_date": end_date,
                "account_ids": account_ids,
                "currency": currency,
            },
            "data_points": data_points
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
    State(state): State<AppState>,
    Query(params): Query<IncomeExpensesQuery>,
) -> Result<Json<ApiResponse<Value>>, StatusCode> {
    let start_date = if let Some(ref d) = params.base.start_date {
        NaiveDate::parse_from_str(d, "%Y-%m-%d").map_err(|_| StatusCode::BAD_REQUEST)?
    } else {
        chrono::Utc::now().date_naive() - chrono::Duration::days(30)
    };

    let end_date = if let Some(ref d) = params.base.end_date {
        NaiveDate::parse_from_str(d, "%Y-%m-%d").map_err(|_| StatusCode::BAD_REQUEST)?
    } else {
        chrono::Utc::now().date_naive()
    };

    let account_ids = if let Some(ref ids_str) = params.base.account_ids {
        parse_account_ids(ids_str).map_err(|_| StatusCode::BAD_REQUEST)?
    } else {
        Vec::new()
    };

    if account_ids.is_empty() {
        return Ok(Json(ApiResponse {
            success: true,
            message: Some("Please select accounts".to_string()),
            data: json!({ "income": [], "expenses": [] }),
        }));
    }

    let transactions = state.data_source.get_transactions(&account_ids, start_date, end_date).await
        .map_err(|e| {
            error!("Failed to fetch transactions: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // Basic aggregation
    let mut income = 0.0;
    let mut expenses = 0.0;

    for tx in transactions {
        let amount: f64 = tx.amount.try_into().unwrap_or(0.0);
        if amount > 0.0 {
            income += amount;
        } else {
            expenses += amount.abs();
        }
    }

    Ok(Json(ApiResponse {
        success: true,
        message: Some("Income/Expenses report generated".to_string()),
        data: json!({
            "income": [{"date": end_date.to_string(), "amount": income}],
            "expenses": [{"date": end_date.to_string(), "amount": expenses}],
            "net": income - expenses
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
    State(state): State<AppState>,
    Query(params): Query<CategoriesQuery>,
) -> Result<Json<ApiResponse<Value>>, StatusCode> {
    let start_date = if let Some(ref d) = params.base.start_date {
        NaiveDate::parse_from_str(d, "%Y-%m-%d").map_err(|_| StatusCode::BAD_REQUEST)?
    } else {
        chrono::Utc::now().date_naive() - chrono::Duration::days(30)
    };

    let end_date = if let Some(ref d) = params.base.end_date {
        NaiveDate::parse_from_str(d, "%Y-%m-%d").map_err(|_| StatusCode::BAD_REQUEST)?
    } else {
        chrono::Utc::now().date_naive()
    };

    let account_ids = if let Some(ref ids_str) = params.base.account_ids {
        parse_account_ids(ids_str).map_err(|_| StatusCode::BAD_REQUEST)?
    } else {
        Vec::new()
    };

    if account_ids.is_empty() {
        return Ok(Json(ApiResponse {
            success: true,
            message: Some("Please select accounts".to_string()),
            data: json!({ "categories": [] }),
        }));
    }

    let transactions = state.data_source.get_transactions(&account_ids, start_date, end_date).await
        .map_err(|e| {
            error!("Failed to fetch transactions: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    // Basic category aggregation
    let mut categories: HashMap<String, f64> = HashMap::new();
    let mut total = 0.0;

    for tx in transactions {
        let amount: f64 = tx.amount.try_into().unwrap_or(0.0);
        if amount < 0.0 {
            let cat = tx.category.unwrap_or_else(|| "Uncategorized".to_string());
            *categories.entry(cat).or_insert(0.0) += amount.abs();
            total += amount.abs();
        }
    }

    let category_data: Vec<Value> = categories.into_iter().map(|(name, amount)| {
        json!({
            "name": name,
            "amount": amount,
            "percentage": if total > 0.0 { (amount / total) * 100.0 } else { 0.0 }
        })
    }).collect();

    Ok(Json(ApiResponse {
        success: true,
        message: Some("Categories report generated".to_string()),
        data: json!({
            "categories": category_data,
            "total_amount": total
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
    State(state): State<AppState>,
    Query(params): Query<BalanceHistoryQuery>,
) -> Result<Json<ApiResponse<Value>>, StatusCode> {
    let end_date = if let Some(ref d) = params.base.end_date {
        NaiveDate::parse_from_str(d, "%Y-%m-%d").map_err(|_| StatusCode::BAD_REQUEST)?
    } else {
        chrono::Utc::now().date_naive()
    };

    let account_ids = if let Some(ref ids_str) = params.base.account_ids {
        parse_account_ids(ids_str).map_err(|_| StatusCode::BAD_REQUEST)?
    } else {
        Vec::new()
    };

    if account_ids.is_empty() {
        return Ok(Json(ApiResponse {
            success: true,
            message: Some("Please select accounts".to_string()),
            data: json!({ "accounts": [] }),
        }));
    }

    let balances = state.data_source.get_account_balances_at_date(&account_ids, end_date).await
        .map_err(|e| {
            error!("Failed to fetch balances: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    let mut account_histories = Vec::new();
    for (id, balance) in balances {
        account_histories.push(json!({
            "account_id": id,
            "account_name": format!("Account {}", id), // Placeholder name
            "history": [
                {
                    "date": end_date.to_string(),
                    "balance": balance,
                    "change": 0.0
                }
            ]
        }));
    }

    Ok(Json(ApiResponse {
        success: true,
        message: Some("Balance history report generated".to_string()),
        data: json!({
            "currency": "USD",
            "accounts": account_histories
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
    State(state): State<AppState>,
    Query(_params): Query<AccountQuery>,
) -> Result<Json<ApiResponse<Vec<Account>>>, StatusCode> {
    match state.data_source.get_accounts().await {
        Ok(accounts) => {
            Ok(Json(ApiResponse {
                success: true,
                message: Some(format!("Retrieved {} accounts from {}", accounts.len(), state.data_source.source_name())),
                data: accounts,
            }))
        },
        Err(e) => {
            error!("Failed to fetch accounts: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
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
async fn get_config(State(state): State<AppState>) -> Json<ApiResponse<Value>> {
    let config_manager = state.config_service.config_manager().await;
    let config = config_manager.get_config();

    Json(ApiResponse {
        success: true,
        message: Some("Configuration retrieved".to_string()),
        data: json!({
            "selectedAccounts": [], // This should come from preferences
            "baseCurrency": config.database.url.as_ref().map_or("USD", |_| "USD"), // Placeholder
            "defaultDateRange": {
                "start": "2024-01-01",
                "end": "2024-12-31"
            },
            "database": {
                "configured": config.database.url.is_some(),
                "connection_type": "postgresql",
                "host": "", // Masked
                "port": 5432,
                "database": "",
                "username": "",
                "password": ""
            },
            "api": {
                "configured": config.api.base_url.is_some() && config.api.token.is_some(),
                "base_url": config.api.base_url.clone().unwrap_or_default(),
                "access_token": "" // Masked
            },
            "preferred_source": "api",
            "cache": {
                "enabled": config.cache.enabled,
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
    State(state): State<AppState>,
    Json(_payload): Json<ConnectionTestPayload>,
) -> Result<Json<ApiResponse<Value>>, StatusCode> {
    // We use the config service to test connections
    let results = state.config_service.test_connections().await;

    let now = chrono::Utc::now().to_rfc3339();

    // Construct a response that matches ConnectionStatus expected by frontend
    let connection_status = json!({
        "database": {
            "connected": results.database.is_connected(),
            "error": if let crate::config::service::ConnectionStatus::Error(e) = &results.database { Some(e.clone()) } else { None },
            "last_tested": now
        },
        "api": {
            "connected": results.api.is_connected(),
            "error": if let crate::config::service::ConnectionStatus::Error(e) = &results.api { Some(e.clone()) } else { None },
            "last_tested": now
        }
    });

    Ok(Json(ApiResponse {
        success: true,
        message: Some("Connection test completed".to_string()),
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
    let uptime = state.metrics.get_uptime_seconds();
    let cache_ok = state.cache_manager.test_connection().await.is_ok();
    let ds_ok = state.data_source.is_available().await;

    Json(json!({
        "application": {
            "name": "Firefly III Reporting Application",
            "version": "0.1.0",
            "build": "dev",
            "uptime_seconds": uptime,
            "uptime_human": format_duration(Duration::from_secs(uptime))
        },
        "system": {
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "timezone": "UTC",
            "rust_version": "unknown",
            "target": "unknown"
        },
        "services": {
            "cache": {
                "available": cache_ok,
                "status": if cache_ok { "healthy" } else { "not_configured_or_error" }
            },
            "data_source": {
                "available": ds_ok,
                "status": if ds_ok { "healthy" } else { "not_configured_or_error" }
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
    let cache_status = state.cache_manager.test_connection().await;
    let ds_available = state.data_source.is_available().await;
    let config_manager = state.config_service.config_manager().await;
    let config = config_manager.get_config();

    Json(json!({
        "connections": {
            "cache": {
                "type": "redis",
                "status": if cache_status.is_ok() { "connected" } else { "not_configured_or_error" },
                "url": config.cache.url.clone(),
                "last_check": chrono::Utc::now().to_rfc3339(),
                "error": if let Err(ref e) = cache_status { Some(e.to_string()) } else { None }
            },
            "database": {
                "type": "postgresql",
                "status": if config.database.enabled && ds_available { "connected" } else if config.database.enabled { "error" } else { "not_configured" },
                "url": config.database.url.as_ref().map_or("not_configured", |u| u),
                "last_check": chrono::Utc::now().to_rfc3339(),
                "error": if config.database.enabled && !ds_available { Some("Database enabled but not available") } else { None }
            },
            "firefly_api": {
                "type": "rest_api",
                "status": if config.api.enabled && ds_available { "connected" } else if config.api.enabled { "error" } else { "not_configured" },
                "url": config.api.base_url.as_ref().map_or("not_configured", |u| u),
                "last_check": chrono::Utc::now().to_rfc3339(),
                "error": if config.api.enabled && !ds_available { Some("API enabled but not available") } else { None }
            }
        },
        "summary": {
            "total_connections": 3,
            "healthy_connections": if ds_available { if cache_status.is_ok() { 2 } else { 1 } } else { if cache_status.is_ok() { 1 } else { 0 } },
            "failed_connections": if !ds_available { 1 } else { 0 },
            "not_configured": if !config.database.enabled && !config.api.enabled { 2 } else { 1 }
        },
        "timestamp": chrono::Utc::now().to_rfc3339()
    }))
}
