use reqwest::{Client, Response, StatusCode};
use serde::{Deserialize, Serialize};
use anyhow::{Result, Context};
use tracing::{debug, info, warn, error};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::api::{ApiAuth, FireflyApiResponse, ApiError, RateLimiter, RetryHandler, RetryConfig, RetryDecision};
use shared::{Account, Transaction, AccountType};

#[derive(Debug, Clone)]
pub struct FireflyApiConfig {
    pub auth: ApiAuth,
    pub retry_config: RetryConfig,
    pub rate_limit_per_minute: u32,
    pub timeout_seconds: u64,
}

impl FireflyApiConfig {
    pub fn new(token: String, base_url: String) -> Self {
        Self {
            auth: ApiAuth::new(token, base_url),
            retry_config: RetryConfig::default(),
            rate_limit_per_minute: 60, // Default to 60 requests per minute
            timeout_seconds: 30,
        }
    }
}

pub struct FireflyApiClient {
    client: Client,
    config: FireflyApiConfig,
    rate_limiter: Arc<Mutex<RateLimiter>>,
    retry_handler: RetryHandler,
}

impl FireflyApiClient {
    /// Create a new Firefly III API client
    pub fn new(config: FireflyApiConfig) -> Result<Self> {
        // Validate configuration
        config.auth.validate_token()?;
        config.auth.validate_base_url()?;

        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(config.timeout_seconds))
            .build()
            .context("Failed to create HTTP client")?;

        let rate_limiter = Arc::new(Mutex::new(RateLimiter::new(config.rate_limit_per_minute)));
        let retry_handler = RetryHandler::new(config.retry_config.clone());

        Ok(Self {
            client,
            config,
            rate_limiter,
            retry_handler,
        })
    }

    /// Test the API connection
    pub async fn test_connection(&self) -> Result<()> {
        info!("Testing Firefly III API connection");

        let response = self.make_request("about", reqwest::Method::GET, None::<()>).await?;

        if response.status().is_success() {
            info!("Firefly III API connection test successful");
            Ok(())
        } else {
            Err(anyhow::anyhow!(
                "API connection test failed with status: {}",
                response.status()
            ))
        }
    }

    /// Fetch all accounts from the API
    pub async fn get_accounts(&self) -> Result<Vec<Account>> {
        debug!("Fetching accounts from Firefly III API");

        let response = self.make_request("accounts", reqwest::Method::GET, None::<()>).await?;
        let api_response: FireflyApiResponse<Vec<FireflyAccount>> = self.parse_response(response).await?;

        let accounts: Result<Vec<Account>> = api_response.data
            .into_iter()
            .map(|firefly_account| firefly_account.try_into())
            .collect();

        let accounts = accounts?;
        debug!("Fetched {} accounts from API", accounts.len());
        Ok(accounts)
    }

    /// Fetch accounts by IDs
    pub async fn get_accounts_by_ids(&self, account_ids: &[i64]) -> Result<Vec<Account>> {
        if account_ids.is_empty() {
            return Ok(Vec::new());
        }

        debug!("Fetching {} accounts by IDs from API", account_ids.len());

        let mut accounts = Vec::new();

        // Firefly III API doesn't support bulk account fetching by IDs,
        // so we need to fetch them individually
        for &account_id in account_ids {
            match self.get_account_by_id(account_id).await {
                Ok(account) => accounts.push(account),
                Err(e) => {
                    warn!("Failed to fetch account {}: {}", account_id, e);
                    // Continue with other accounts rather than failing completely
                }
            }
        }

        debug!("Successfully fetched {} out of {} requested accounts", accounts.len(), account_ids.len());
        Ok(accounts)
    }

    /// Fetch a single account by ID
    pub async fn get_account_by_id(&self, account_id: i64) -> Result<Account> {
        debug!("Fetching account {} from API", account_id);

        let endpoint = format!("accounts/{}", account_id);
        let response = self.make_request(&endpoint, reqwest::Method::GET, None::<()>).await?;
        let api_response: FireflyApiResponse<FireflyAccount> = self.parse_response(response).await?;

        api_response.data.try_into()
    }

    /// Fetch transactions for specific accounts within a date range
    pub async fn get_transactions(
        &self,
        account_ids: &[i64],
        start_date: NaiveDate,
        end_date: NaiveDate,
    ) -> Result<Vec<Transaction>> {
        if account_ids.is_empty() {
            return Ok(Vec::new());
        }

        debug!(
            "Fetching transactions for {} accounts from {} to {}",
            account_ids.len(),
            start_date,
            end_date
        );

        let mut all_transactions = Vec::new();

        // Fetch transactions for each account
        for &account_id in account_ids {
            match self.get_transactions_for_account(account_id, start_date, end_date).await {
                Ok(mut transactions) => {
                    all_transactions.append(&mut transactions);
                }
                Err(e) => {
                    warn!("Failed to fetch transactions for account {}: {}", account_id, e);
                    // Continue with other accounts
                }
            }
        }

        // Sort by date descending, then by ID descending
        all_transactions.sort_by(|a, b| {
            b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id))
        });

        debug!("Fetched {} total transactions from API", all_transactions.len());
        Ok(all_transactions)
    }

    /// Fetch transactions for a single account
    async fn get_transactions_for_account(
        &self,
        account_id: i64,
        start_date: NaiveDate,
        end_date: NaiveDate,
    ) -> Result<Vec<Transaction>> {
        let endpoint = format!(
            "accounts/{}/transactions?start={}&end={}",
            account_id,
            start_date.format("%Y-%m-%d"),
            end_date.format("%Y-%m-%d")
        );

        let response = self.make_request(&endpoint, reqwest::Method::GET, None::<()>).await?;
        let api_response: FireflyApiResponse<Vec<FireflyTransaction>> = self.parse_response(response).await?;

        let transactions: Result<Vec<Transaction>> = api_response.data
            .into_iter()
            .map(|firefly_transaction| firefly_transaction.try_into())
            .collect();

        transactions
    }

    /// Make an HTTP request with rate limiting and retry logic
    async fn make_request<T: Serialize>(
        &self,
        endpoint: &str,
        method: reqwest::Method,
        body: Option<T>,
    ) -> Result<Response> {
        let url = self.config.auth.get_endpoint_url(endpoint)?;
        let headers = self.config.auth.create_headers()?;

        self.retry_handler.execute(|| async {
            // Apply rate limiting
            {
                let mut rate_limiter = self.rate_limiter.lock().await;
                rate_limiter.acquire().await;
            }

            debug!("Making {} request to: {}", method, url);

            let mut request = self.client.request(method.clone(), &url).headers(headers.clone());

            if let Some(ref body) = body {
                request = request.json(body);
            }

            let response = request.send().await
                .context("Failed to send HTTP request")?;

            let status = response.status();
            debug!("Received response with status: {}", status);

            // Check if we should retry based on status code
            match self.retry_handler.should_retry_status(status) {
                RetryDecision::Retry => {
                    let error_msg = format!("HTTP request failed with status: {}", status);
                    Err(anyhow::anyhow!(error_msg))
                }
                RetryDecision::Stop => Ok(response),
            }
        }).await
    }

    /// Parse API response and handle errors
    async fn parse_response<T: for<'de> Deserialize<'de>>(&self, response: Response) -> Result<T> {
        let status = response.status();
        let response_text = response.text().await
            .context("Failed to read response body")?;

        if status.is_success() {
            serde_json::from_str(&response_text)
                .with_context(|| format!("Failed to parse successful response: {}", response_text))
        } else {
            // Try to parse as API error
            if let Ok(api_error) = serde_json::from_str::<ApiError>(&response_text) {
                Err(anyhow::anyhow!("API error: {}", api_error.message))
            } else {
                Err(anyhow::anyhow!(
                    "HTTP {} error: {}",
                    status,
                    response_text
                ))
            }
        }
    }
}

// Firefly III API response structures
#[derive(Debug, Deserialize)]
struct FireflyAccount {
    id: String,
    attributes: FireflyAccountAttributes,
}

#[derive(Debug, Deserialize)]
struct FireflyAccountAttributes {
    name: String,
    #[serde(rename = "type")]
    account_type: String,
    currency_code: Option<String>,
    current_balance: Option<String>,
    include_net_worth: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct FireflyTransaction {
    id: String,
    attributes: FireflyTransactionAttributes,
}

#[derive(Debug, Deserialize)]
struct FireflyTransactionAttributes {
    date: String,
    amount: String,
    currency_code: Option<String>,
    source_id: Option<String>,
    destination_id: Option<String>,
    category_name: Option<String>,
    description: String,
}

// Conversion implementations
impl TryFrom<FireflyAccount> for Account {
    type Error = anyhow::Error;

    fn try_from(firefly_account: FireflyAccount) -> Result<Self> {
        let id: i64 = firefly_account.id.parse()
            .context("Failed to parse account ID")?;

        let account_type = match firefly_account.attributes.account_type.as_str() {
            "asset" => AccountType::Asset,
            "expense" => AccountType::Expense,
            "revenue" => AccountType::Revenue,
            "liability" => AccountType::Liability,
            "initial-balance" => AccountType::Initial,
            _ => AccountType::Asset, // Default fallback
        };

        let currency_code = firefly_account.attributes.currency_code
            .unwrap_or_else(|| "USD".to_string());

        let current_balance = if let Some(balance_str) = firefly_account.attributes.current_balance {
            balance_str.parse::<Decimal>()
                .context("Failed to parse account balance")?
        } else {
            Decimal::ZERO
        };

        let include_net_worth = firefly_account.attributes.include_net_worth
            .unwrap_or(true);

        Ok(Account::new(
            id,
            firefly_account.attributes.name,
            account_type,
            currency_code,
            current_balance,
            include_net_worth,
        ).context("Failed to create Account from API response")?)
    }
}

impl TryFrom<FireflyTransaction> for Transaction {
    type Error = anyhow::Error;

    fn try_from(firefly_transaction: FireflyTransaction) -> Result<Self> {
        let id: i64 = firefly_transaction.id.parse()
            .context("Failed to parse transaction ID")?;

        let date = NaiveDate::parse_from_str(&firefly_transaction.attributes.date, "%Y-%m-%d")
            .context("Failed to parse transaction date")?;

        let amount = firefly_transaction.attributes.amount.parse::<Decimal>()
            .context("Failed to parse transaction amount")?;

        let currency_code = firefly_transaction.attributes.currency_code
            .unwrap_or_else(|| "USD".to_string());

        let source_account_id = if let Some(source_id) = firefly_transaction.attributes.source_id {
            Some(source_id.parse::<i64>().context("Failed to parse source account ID")?)
        } else {
            None
        };

        let destination_account_id = if let Some(dest_id) = firefly_transaction.attributes.destination_id {
            Some(dest_id.parse::<i64>().context("Failed to parse destination account ID")?)
        } else {
            None
        };

        Ok(Transaction::new(
            id,
            date,
            amount,
            currency_code,
            source_account_id,
            destination_account_id,
            firefly_transaction.attributes.category_name,
            firefly_transaction.attributes.description,
        ).context("Failed to create Transaction from API response")?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_firefly_api_config_creation() {
        let config = FireflyApiConfig::new(
            "test_token".to_string(),
            "https://firefly.example.com".to_string(),
        );

        assert_eq!(config.auth.token, "test_token");
        assert_eq!(config.auth.base_url, "https://firefly.example.com");
        assert_eq!(config.rate_limit_per_minute, 60);
        assert_eq!(config.timeout_seconds, 30);
    }

    #[test]
    fn test_firefly_account_conversion() {
        let firefly_account = FireflyAccount {
            id: "123".to_string(),
            attributes: FireflyAccountAttributes {
                name: "Test Account".to_string(),
                account_type: "asset".to_string(),
                currency_code: Some("USD".to_string()),
                current_balance: Some("1000.50".to_string()),
                include_net_worth: Some(true),
            },
        };

        let account: Account = firefly_account.try_into().unwrap();
        assert_eq!(account.id, 123);
        assert_eq!(account.name, "Test Account");
        assert!(matches!(account.account_type, AccountType::Asset));
        assert_eq!(account.currency_code, "USD");
        assert_eq!(account.current_balance, Decimal::new(100050, 2));
        assert!(account.include_net_worth);
    }

    #[test]
    fn test_firefly_transaction_conversion() {
        let firefly_transaction = FireflyTransaction {
            id: "456".to_string(),
            attributes: FireflyTransactionAttributes {
                date: "2023-12-01".to_string(),
                amount: "25.75".to_string(),
                currency_code: Some("USD".to_string()),
                source_id: Some("1".to_string()),
                destination_id: Some("2".to_string()),
                category_name: Some("Groceries".to_string()),
                description: "Weekly shopping".to_string(),
            },
        };

        let transaction: Transaction = firefly_transaction.try_into().unwrap();
        assert_eq!(transaction.id, 456);
        assert_eq!(transaction.date, NaiveDate::from_ymd_opt(2023, 12, 1).unwrap());
        assert_eq!(transaction.amount, Decimal::new(2575, 2));
        assert_eq!(transaction.currency_code, "USD");
        assert_eq!(transaction.source_account_id, Some(1));
        assert_eq!(transaction.destination_account_id, Some(2));
        assert_eq!(transaction.category, Some("Groceries".to_string()));
        assert_eq!(transaction.description, "Weekly shopping");
    }
}
