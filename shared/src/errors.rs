use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database connection failed: {0}")]
    DatabaseConnection(String),
    
    #[error("API connection failed: {0}")]
    ApiConnection(String),
    
    #[error("Data validation error: {0}")]
    Validation(#[from] ValidationError),
    
    #[error("Currency conversion error: {0}")]
    CurrencyConversion(String),
    
    #[error("Cache error: {0}")]
    Cache(String),
    
    #[error("Configuration error: {0}")]
    Configuration(String),
    
    #[error("Not found: {0}")]
    NotFound(String),
}

#[derive(Error, Debug)]
pub enum ValidationError {
    #[error("Invalid account ID: {0}")]
    InvalidAccountId(i64),
    
    #[error("Account name cannot be empty")]
    EmptyAccountName,
    
    #[error("Invalid currency code: {0} (must be 3 uppercase letters)")]
    InvalidCurrencyCode(String),
    
    #[error("Invalid transaction ID: {0}")]
    InvalidTransactionId(i64),
    
    #[error("Transaction amount cannot be zero")]
    ZeroTransactionAmount,
    
    #[error("Transaction must have at least one account ID (source or destination)")]
    MissingAccountIds,
    
    #[error("Transaction description cannot be empty")]
    EmptyTransactionDescription,
    
    #[error("Invalid date range: start date {start} is after end date {end}. {message}")]
    InvalidDateRange {
        start: NaiveDate,
        end: NaiveDate,
        message: String,
    },
    
    #[error("No accounts selected for report")]
    NoAccountsSelected,
    
    #[error("Invalid exchange rate: {0} (must be positive)")]
    InvalidExchangeRate(rust_decimal::Decimal),
    
    #[error("Data source error: {0}")]
    DataSourceError(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ErrorResponse {
    pub error_code: String,
    pub message: String,
    pub details: Option<String>,
    pub suggested_actions: Vec<String>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}