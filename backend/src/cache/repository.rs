use anyhow::Result;
use async_trait::async_trait;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use shared::{Account, Transaction};
use std::sync::Arc;
use tracing::{debug, info, warn};

use crate::cache::{CacheKey, CacheManager};
use crate::data_source::DataSource;

/// Repository trait for account operations
#[async_trait]
pub trait AccountRepository: Send + Sync {
    /// Get all accounts
    async fn get_accounts(&self) -> Result<Vec<Account>>;

    /// Get accounts by their IDs
    async fn get_accounts_by_ids(&self, account_ids: &[i64]) -> Result<Vec<Account>>;

    /// Invalidate cached account data
    async fn invalidate_accounts(&self, account_ids: &[i64]) -> Result<()>;

    /// Warm up cache with account data
    async fn warm_cache(&self) -> Result<()>;
}

/// Repository trait for transaction operations
#[async_trait]
pub trait TransactionRepository: Send + Sync {
    /// Get transactions for specific accounts within a date range
    async fn get_transactions(
        &self,
        account_ids: &[i64],
        start_date: NaiveDate,
        end_date: NaiveDate,
    ) -> Result<Vec<Transaction>>;

    /// Get account balances at a specific date
    async fn get_account_balances_at_date(
        &self,
        account_ids: &[i64],
        date: NaiveDate,
    ) -> Result<Vec<(i64, Decimal)>>;

    /// Invalidate cached transaction data for accounts
    async fn invalidate_transactions(&self, account_ids: &[i64]) -> Result<()>;

    /// Warm up cache with frequently accessed transaction data
    async fn warm_transaction_cache(&self, account_ids: &[i64], date_range: (NaiveDate, NaiveDate)) -> Result<()>;
}

/// Cache-aware account repository implementation
pub struct CachedAccountRepository {
    data_source: Arc<dyn DataSource>,
    cache_manager: Arc<CacheManager>,
}

impl CachedAccountRepository {
    /// Create a new cached account repository
    pub fn new(data_source: Arc<dyn DataSource>, cache_manager: Arc<CacheManager>) -> Self {
        Self {
            data_source,
            cache_manager,
        }
    }

    /// Get data source for direct access if needed
    pub fn data_source(&self) -> &Arc<dyn DataSource> {
        &self.data_source
    }

    /// Get cache manager for direct access if needed
    pub fn cache_manager(&self) -> &Arc<CacheManager> {
        &self.cache_manager
    }
}

#[async_trait]
impl AccountRepository for CachedAccountRepository {
    async fn get_accounts(&self) -> Result<Vec<Account>> {
        let cache_key = CacheKey::AllAccounts;

        // Try to get from cache first
        if let Some(accounts) = self.cache_manager.get::<Vec<Account>>(&cache_key).await? {
            debug!("Retrieved {} accounts from cache", accounts.len());
            return Ok(accounts);
        }

        // Cache miss - fetch from data source
        debug!("Cache miss for all accounts, fetching from data source");
        let accounts = self.data_source.get_accounts().await?;

        // Cache the result
        if let Err(e) = self.cache_manager.set(&cache_key, &accounts).await {
            warn!("Failed to cache accounts: {}", e);
        } else {
            debug!("Cached {} accounts", accounts.len());
        }

        Ok(accounts)
    }

    async fn get_accounts_by_ids(&self, account_ids: &[i64]) -> Result<Vec<Account>> {
        if account_ids.is_empty() {
            return Ok(Vec::new());
        }

        let cache_key = CacheKey::AccountsByIds(account_ids.to_vec());

        // Try to get from cache first
        if let Some(accounts) = self.cache_manager.get::<Vec<Account>>(&cache_key).await? {
            debug!("Retrieved {} accounts by IDs from cache", accounts.len());
            return Ok(accounts);
        }

        // Cache miss - fetch from data source
        debug!("Cache miss for accounts by IDs: {:?}, fetching from data source", account_ids);
        let accounts = self.data_source.get_accounts_by_ids(account_ids).await?;

        // Cache the result
        if let Err(e) = self.cache_manager.set(&cache_key, &accounts).await {
            warn!("Failed to cache accounts by IDs: {}", e);
        } else {
            debug!("Cached {} accounts by IDs", accounts.len());
        }

        Ok(accounts)
    }

    async fn invalidate_accounts(&self, account_ids: &[i64]) -> Result<()> {
        info!("Invalidating account cache for IDs: {:?}", account_ids);
        
        let invalidated = self.cache_manager.invalidate_accounts(account_ids).await?;
        
        info!("Invalidated {} cache entries for accounts", invalidated);
        Ok(())
    }

    async fn warm_cache(&self) -> Result<()> {
        info!("Warming up account cache");

        // Fetch all accounts and cache them
        match self.data_source.get_accounts().await {
            Ok(accounts) => {
                let cache_key = CacheKey::AllAccounts;
                if let Err(e) = self.cache_manager.set(&cache_key, &accounts).await {
                    warn!("Failed to warm up accounts cache: {}", e);
                } else {
                    info!("Warmed up cache with {} accounts", accounts.len());
                }
            }
            Err(e) => {
                warn!("Failed to fetch accounts for cache warming: {}", e);
            }
        }

        Ok(())
    }
}

/// Cache-aware transaction repository implementation
pub struct CachedTransactionRepository {
    data_source: Arc<dyn DataSource>,
    cache_manager: Arc<CacheManager>,
}

impl CachedTransactionRepository {
    /// Create a new cached transaction repository
    pub fn new(data_source: Arc<dyn DataSource>, cache_manager: Arc<CacheManager>) -> Self {
        Self {
            data_source,
            cache_manager,
        }
    }

    /// Get data source for direct access if needed
    pub fn data_source(&self) -> &Arc<dyn DataSource> {
        &self.data_source
    }

    /// Get cache manager for direct access if needed
    pub fn cache_manager(&self) -> &Arc<CacheManager> {
        &self.cache_manager
    }
}

#[async_trait]
impl TransactionRepository for CachedTransactionRepository {
    async fn get_transactions(
        &self,
        account_ids: &[i64],
        start_date: NaiveDate,
        end_date: NaiveDate,
    ) -> Result<Vec<Transaction>> {
        if account_ids.is_empty() {
            return Ok(Vec::new());
        }

        let cache_key = CacheKey::Transactions {
            account_ids: account_ids.to_vec(),
            start_date,
            end_date,
        };

        // Try to get from cache first
        if let Some(transactions) = self.cache_manager.get::<Vec<Transaction>>(&cache_key).await? {
            debug!(
                "Retrieved {} transactions from cache for accounts {:?} from {} to {}",
                transactions.len(),
                account_ids,
                start_date,
                end_date
            );
            return Ok(transactions);
        }

        // Cache miss - fetch from data source
        debug!(
            "Cache miss for transactions, fetching from data source for accounts {:?} from {} to {}",
            account_ids, start_date, end_date
        );
        let transactions = self
            .data_source
            .get_transactions(account_ids, start_date, end_date)
            .await?;

        // Cache the result
        if let Err(e) = self.cache_manager.set(&cache_key, &transactions).await {
            warn!("Failed to cache transactions: {}", e);
        } else {
            debug!("Cached {} transactions", transactions.len());
        }

        Ok(transactions)
    }

    async fn get_account_balances_at_date(
        &self,
        account_ids: &[i64],
        date: NaiveDate,
    ) -> Result<Vec<(i64, Decimal)>> {
        if account_ids.is_empty() {
            return Ok(Vec::new());
        }

        let cache_key = CacheKey::AccountBalances {
            account_ids: account_ids.to_vec(),
            date,
        };

        // Try to get from cache first
        if let Some(balances) = self.cache_manager.get::<Vec<(i64, Decimal)>>(&cache_key).await? {
            debug!(
                "Retrieved {} account balances from cache for date {}",
                balances.len(),
                date
            );
            return Ok(balances);
        }

        // Cache miss - fetch from data source
        debug!(
            "Cache miss for account balances, fetching from data source for accounts {:?} at date {}",
            account_ids, date
        );
        let balances = self
            .data_source
            .get_account_balances_at_date(account_ids, date)
            .await?;

        // Cache the result
        if let Err(e) = self.cache_manager.set(&cache_key, &balances).await {
            warn!("Failed to cache account balances: {}", e);
        } else {
            debug!("Cached {} account balances", balances.len());
        }

        Ok(balances)
    }

    async fn invalidate_transactions(&self, account_ids: &[i64]) -> Result<()> {
        info!("Invalidating transaction cache for account IDs: {:?}", account_ids);
        
        let invalidated = self.cache_manager.invalidate_accounts(account_ids).await?;
        
        info!("Invalidated {} cache entries for transactions", invalidated);
        Ok(())
    }

    async fn warm_transaction_cache(
        &self,
        account_ids: &[i64],
        date_range: (NaiveDate, NaiveDate),
    ) -> Result<()> {
        info!(
            "Warming up transaction cache for accounts {:?} from {} to {}",
            account_ids, date_range.0, date_range.1
        );

        // Fetch transactions for the date range and cache them
        match self
            .data_source
            .get_transactions(account_ids, date_range.0, date_range.1)
            .await
        {
            Ok(transactions) => {
                let cache_key = CacheKey::Transactions {
                    account_ids: account_ids.to_vec(),
                    start_date: date_range.0,
                    end_date: date_range.1,
                };
                if let Err(e) = self.cache_manager.set(&cache_key, &transactions).await {
                    warn!("Failed to warm up transaction cache: {}", e);
                } else {
                    info!("Warmed up cache with {} transactions", transactions.len());
                }
            }
            Err(e) => {
                warn!("Failed to fetch transactions for cache warming: {}", e);
            }
        }

        // Also warm up account balances at the end date
        match self
            .data_source
            .get_account_balances_at_date(account_ids, date_range.1)
            .await
        {
            Ok(balances) => {
                let cache_key = CacheKey::AccountBalances {
                    account_ids: account_ids.to_vec(),
                    date: date_range.1,
                };
                if let Err(e) = self.cache_manager.set(&cache_key, &balances).await {
                    warn!("Failed to warm up balance cache: {}", e);
                } else {
                    info!("Warmed up cache with {} account balances", balances.len());
                }
            }
            Err(e) => {
                warn!("Failed to fetch account balances for cache warming: {}", e);
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cache::{CacheManagerConfig, RedisCacheConfig};
    use crate::data_source::{DataSource, DataSourceHealth, HealthCheckableDataSource};
    use chrono::NaiveDate;
    use rust_decimal::Decimal;
    use shared::{Account, AccountType, Transaction};
    use std::collections::HashMap;
    use std::sync::Mutex;

    /// Mock data source for testing
    struct MockDataSource {
        accounts: Vec<Account>,
        transactions: Vec<Transaction>,
        balances: Mutex<HashMap<(Vec<i64>, NaiveDate), Vec<(i64, Decimal)>>>,
    }

    impl MockDataSource {
        fn new() -> Self {
            let accounts = vec![
                Account {
                    id: 1,
                    name: "Test Account 1".to_string(),
                    account_type: AccountType::Asset,
                    currency_code: "USD".to_string(),
                    current_balance: Decimal::new(1000, 2),
                    include_net_worth: true,
                },
                Account {
                    id: 2,
                    name: "Test Account 2".to_string(),
                    account_type: AccountType::Liability,
                    currency_code: "USD".to_string(),
                    current_balance: Decimal::new(-500, 2),
                    include_net_worth: true,
                },
            ];

            let transactions = vec![
                Transaction {
                    id: 1,
                    date: NaiveDate::from_ymd_opt(2023, 1, 1).unwrap(),
                    amount: Decimal::new(100, 2),
                    currency_code: "USD".to_string(),
                    source_account_id: Some(1),
                    destination_account_id: Some(2),
                    category: Some("Test Category".to_string()),
                    description: "Test Transaction".to_string(),
                },
            ];

            let mut balances = HashMap::new();
            balances.insert(
                (vec![1, 2], NaiveDate::from_ymd_opt(2023, 1, 1).unwrap()),
                vec![(1, Decimal::new(1000, 2)), (2, Decimal::new(-500, 2))],
            );

            Self {
                accounts,
                transactions,
                balances: Mutex::new(balances),
            }
        }
    }

    #[async_trait]
    impl DataSource for MockDataSource {
        async fn test_connection(&self) -> Result<()> {
            Ok(())
        }

        fn source_name(&self) -> &'static str {
            "mock"
        }

        async fn is_available(&self) -> bool {
            true
        }

        async fn get_accounts(&self) -> Result<Vec<Account>> {
            Ok(self.accounts.clone())
        }

        async fn get_accounts_by_ids(&self, account_ids: &[i64]) -> Result<Vec<Account>> {
            Ok(self
                .accounts
                .iter()
                .filter(|account| account_ids.contains(&account.id))
                .cloned()
                .collect())
        }

        async fn get_transactions(
            &self,
            _account_ids: &[i64],
            _start_date: NaiveDate,
            _end_date: NaiveDate,
        ) -> Result<Vec<Transaction>> {
            Ok(self.transactions.clone())
        }

        async fn get_account_balances_at_date(
            &self,
            account_ids: &[i64],
            date: NaiveDate,
        ) -> Result<Vec<(i64, Decimal)>> {
            let balances = self.balances.lock().unwrap();
            let key = (account_ids.to_vec(), date);
            Ok(balances.get(&key).cloned().unwrap_or_default())
        }
    }

    #[async_trait]
    impl HealthCheckableDataSource for MockDataSource {
        async fn health_check(&self) -> DataSourceHealth {
            DataSourceHealth::Healthy
        }

        async fn detailed_health(&self) -> Result<serde_json::Value> {
            Ok(serde_json::json!({"status": "healthy"}))
        }
    }

    #[tokio::test]
    async fn test_cached_account_repository() {
        let data_source = Arc::new(MockDataSource::new());
        let redis_config = RedisCacheConfig::default();
        let cache_config = CacheManagerConfig::default();
        
        // Use a mock cache manager for testing
        let cache_manager = Arc::new(
            CacheManager::new_with_redis(redis_config, cache_config)
                .expect("Failed to create cache manager")
        );

        let repo = CachedAccountRepository::new(data_source.clone(), cache_manager);

        // Test get_accounts
        let accounts = repo.get_accounts().await.unwrap();
        assert_eq!(accounts.len(), 2);
        assert_eq!(accounts[0].name, "Test Account 1");

        // Test get_accounts_by_ids
        let accounts_by_ids = repo.get_accounts_by_ids(&[1]).await.unwrap();
        assert_eq!(accounts_by_ids.len(), 1);
        assert_eq!(accounts_by_ids[0].id, 1);

        // Test empty account IDs
        let empty_accounts = repo.get_accounts_by_ids(&[]).await.unwrap();
        assert!(empty_accounts.is_empty());
    }

    #[tokio::test]
    async fn test_cached_transaction_repository() {
        let data_source = Arc::new(MockDataSource::new());
        let redis_config = RedisCacheConfig::default();
        let cache_config = CacheManagerConfig::default();
        
        let cache_manager = Arc::new(
            CacheManager::new_with_redis(redis_config, cache_config)
                .expect("Failed to create cache manager")
        );

        let repo = CachedTransactionRepository::new(data_source.clone(), cache_manager);

        let start_date = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let end_date = NaiveDate::from_ymd_opt(2023, 12, 31).unwrap();

        // Test get_transactions
        let transactions = repo.get_transactions(&[1, 2], start_date, end_date).await.unwrap();
        assert_eq!(transactions.len(), 1);
        assert_eq!(transactions[0].description, "Test Transaction");

        // Test get_account_balances_at_date
        let balances = repo
            .get_account_balances_at_date(&[1, 2], start_date)
            .await
            .unwrap();
        assert_eq!(balances.len(), 2);

        // Test empty account IDs
        let empty_transactions = repo.get_transactions(&[], start_date, end_date).await.unwrap();
        assert!(empty_transactions.is_empty());

        let empty_balances = repo.get_account_balances_at_date(&[], start_date).await.unwrap();
        assert!(empty_balances.is_empty());
    }
}