use chrono::NaiveDate;
use std::fmt;

/// Generates consistent cache keys for different data types
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CacheKey {
    /// Cache key for all accounts
    AllAccounts,
    /// Cache key for specific accounts by IDs
    AccountsByIds(Vec<i64>),
    /// Cache key for transactions by account IDs and date range
    Transactions {
        account_ids: Vec<i64>,
        start_date: NaiveDate,
        end_date: NaiveDate,
    },
    /// Cache key for account balances at a specific date
    AccountBalances {
        account_ids: Vec<i64>,
        date: NaiveDate,
    },
    /// Cache key for net worth calculation
    NetWorth {
        account_ids: Vec<i64>,
        start_date: NaiveDate,
        end_date: NaiveDate,
    },
    /// Cache key for health check results
    HealthCheck(String), // data source name
}

impl CacheKey {
    /// Generate a string representation of the cache key
    pub fn to_string(&self) -> String {
        match self {
            CacheKey::AllAccounts => "accounts:all".to_string(),
            CacheKey::AccountsByIds(ids) => {
                let mut sorted_ids = ids.clone();
                sorted_ids.sort();
                format!("accounts:ids:{}", sorted_ids.iter()
                    .map(|id| id.to_string())
                    .collect::<Vec<_>>()
                    .join(","))
            },
            CacheKey::Transactions { account_ids, start_date, end_date } => {
                let mut sorted_ids = account_ids.clone();
                sorted_ids.sort();
                format!("transactions:{}:{}:{}",
                    sorted_ids.iter()
                        .map(|id| id.to_string())
                        .collect::<Vec<_>>()
                        .join(","),
                    start_date.format("%Y-%m-%d"),
                    end_date.format("%Y-%m-%d"))
            },
            CacheKey::AccountBalances { account_ids, date } => {
                let mut sorted_ids = account_ids.clone();
                sorted_ids.sort();
                format!("balances:{}:{}",
                    sorted_ids.iter()
                        .map(|id| id.to_string())
                        .collect::<Vec<_>>()
                        .join(","),
                    date.format("%Y-%m-%d"))
            },
            CacheKey::NetWorth { account_ids, start_date, end_date } => {
                let mut sorted_ids = account_ids.clone();
                sorted_ids.sort();
                format!("networth:{}:{}:{}",
                    sorted_ids.iter()
                        .map(|id| id.to_string())
                        .collect::<Vec<_>>()
                        .join(","),
                    start_date.format("%Y-%m-%d"),
                    end_date.format("%Y-%m-%d"))
            },
            CacheKey::HealthCheck(source_name) => {
                format!("health:{}", source_name)
            },
        }
    }

    /// Get the cache key prefix for pattern-based operations
    pub fn prefix(&self) -> String {
        match self {
            CacheKey::AllAccounts | CacheKey::AccountsByIds(_) => "accounts:".to_string(),
            CacheKey::Transactions { .. } => "transactions:".to_string(),
            CacheKey::AccountBalances { .. } => "balances:".to_string(),
            CacheKey::NetWorth { .. } => "networth:".to_string(),
            CacheKey::HealthCheck(_) => "health:".to_string(),
        }
    }

    /// Create a cache key for invalidating all account-related data
    pub fn account_invalidation_pattern(account_ids: &[i64]) -> Vec<String> {
        let mut patterns = Vec::new();
        
        // Add patterns for different cache types that might contain these accounts
        patterns.push("accounts:*".to_string());
        patterns.push("transactions:*".to_string());
        patterns.push("balances:*".to_string());
        patterns.push("networth:*".to_string());
        
        // Add specific patterns for these account IDs
        for account_id in account_ids {
            patterns.push(format!("*:*{}*", account_id));
        }
        
        patterns
    }
}

impl fmt::Display for CacheKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn test_all_accounts_key() {
        let key = CacheKey::AllAccounts;
        assert_eq!(key.to_string(), "accounts:all");
        assert_eq!(key.prefix(), "accounts:");
    }

    #[test]
    fn test_accounts_by_ids_key() {
        let key = CacheKey::AccountsByIds(vec![3, 1, 2]);
        assert_eq!(key.to_string(), "accounts:ids:1,2,3"); // Should be sorted
        assert_eq!(key.prefix(), "accounts:");
    }

    #[test]
    fn test_transactions_key() {
        let start_date = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let end_date = NaiveDate::from_ymd_opt(2023, 12, 31).unwrap();
        let key = CacheKey::Transactions {
            account_ids: vec![2, 1],
            start_date,
            end_date,
        };
        assert_eq!(key.to_string(), "transactions:1,2:2023-01-01:2023-12-31");
        assert_eq!(key.prefix(), "transactions:");
    }

    #[test]
    fn test_account_balances_key() {
        let date = NaiveDate::from_ymd_opt(2023, 6, 15).unwrap();
        let key = CacheKey::AccountBalances {
            account_ids: vec![1, 3, 2],
            date,
        };
        assert_eq!(key.to_string(), "balances:1,2,3:2023-06-15");
        assert_eq!(key.prefix(), "balances:");
    }

    #[test]
    fn test_net_worth_key() {
        let start_date = NaiveDate::from_ymd_opt(2023, 1, 1).unwrap();
        let end_date = NaiveDate::from_ymd_opt(2023, 12, 31).unwrap();
        let key = CacheKey::NetWorth {
            account_ids: vec![1, 2],
            start_date,
            end_date,
        };
        assert_eq!(key.to_string(), "networth:1,2:2023-01-01:2023-12-31");
        assert_eq!(key.prefix(), "networth:");
    }

    #[test]
    fn test_health_check_key() {
        let key = CacheKey::HealthCheck("database".to_string());
        assert_eq!(key.to_string(), "health:database");
        assert_eq!(key.prefix(), "health:");
    }

    #[test]
    fn test_account_invalidation_patterns() {
        let patterns = CacheKey::account_invalidation_pattern(&[1, 2]);
        assert!(patterns.contains(&"accounts:*".to_string()));
        assert!(patterns.contains(&"transactions:*".to_string()));
        assert!(patterns.contains(&"balances:*".to_string()));
        assert!(patterns.contains(&"networth:*".to_string()));
        assert!(patterns.contains(&"*:*1*".to_string()));
        assert!(patterns.contains(&"*:*2*".to_string()));
    }

    #[test]
    fn test_cache_key_equality() {
        let key1 = CacheKey::AccountsByIds(vec![1, 2, 3]);
        let key2 = CacheKey::AccountsByIds(vec![3, 1, 2]); // Different order
        assert_eq!(key1.to_string(), key2.to_string()); // Should be same after sorting
    }
}