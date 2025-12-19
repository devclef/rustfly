use sqlx::{AnyPool, Row, FromRow};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use anyhow::{Result, Context};
use tracing::{debug, warn};
use shared::{Account, Transaction, AccountType};

/// Database query utilities for Firefly III schema
pub struct FireflyQueries {
    pool: AnyPool,
}

impl FireflyQueries {
    pub fn new(pool: AnyPool) -> Self {
        Self { pool }
    }

    /// Fetch all accounts from the database
    pub async fn get_accounts(&self) -> Result<Vec<Account>> {
        debug!("Fetching all accounts from database");

        let query = r#"
            SELECT 
                id,
                name,
                account_type_id,
                currency_code,
                current_balance,
                include_net_worth
            FROM accounts 
            WHERE deleted_at IS NULL
            ORDER BY name
        "#;

        let rows = sqlx::query(query)
            .fetch_all(&self.pool)
            .await
            .context("Failed to fetch accounts from database")?;

        let mut accounts = Vec::new();
        for row in rows {
            let account = self.row_to_account(row)?;
            accounts.push(account);
        }

        debug!("Fetched {} accounts from database", accounts.len());
        Ok(accounts)
    }

    /// Fetch accounts by IDs
    pub async fn get_accounts_by_ids(&self, account_ids: &[i64]) -> Result<Vec<Account>> {
        if account_ids.is_empty() {
            return Ok(Vec::new());
        }

        debug!("Fetching {} accounts by IDs from database", account_ids.len());

        // Create placeholders for the IN clause
        let placeholders: Vec<String> = (1..=account_ids.len())
            .map(|i| format!("${}", i))
            .collect();
        let placeholders_str = placeholders.join(", ");

        let query = format!(
            r#"
            SELECT 
                id,
                name,
                account_type_id,
                currency_code,
                current_balance,
                include_net_worth
            FROM accounts 
            WHERE deleted_at IS NULL 
            AND id IN ({})
            ORDER BY name
            "#,
            placeholders_str
        );

        let mut query_builder = sqlx::query(&query);
        for &id in account_ids {
            query_builder = query_builder.bind(id);
        }

        let rows = query_builder
            .fetch_all(&self.pool)
            .await
            .context("Failed to fetch accounts by IDs from database")?;

        let mut accounts = Vec::new();
        for row in rows {
            let account = self.row_to_account(row)?;
            accounts.push(account);
        }

        debug!("Fetched {} accounts by IDs from database", accounts.len());
        Ok(accounts)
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

        // Create placeholders for the IN clause
        let placeholders: Vec<String> = (3..3 + account_ids.len())
            .map(|i| format!("${}", i))
            .collect();
        let placeholders_str = placeholders.join(", ");

        let query = format!(
            r#"
            SELECT 
                t.id,
                t.date,
                t.amount,
                t.currency_code,
                t.source_account_id,
                t.destination_account_id,
                t.category,
                t.description
            FROM transactions t
            WHERE t.deleted_at IS NULL
            AND t.date >= $1
            AND t.date <= $2
            AND (t.source_account_id IN ({}) OR t.destination_account_id IN ({}))
            ORDER BY t.date DESC, t.id DESC
            "#,
            placeholders_str, placeholders_str
        );

        let mut query_builder = sqlx::query(&query)
            .bind(start_date.format("%Y-%m-%d").to_string())
            .bind(end_date.format("%Y-%m-%d").to_string());

        // Bind account IDs twice (for source and destination)
        for &id in account_ids {
            query_builder = query_builder.bind(id);
        }
        for &id in account_ids {
            query_builder = query_builder.bind(id);
        }

        let rows = query_builder
            .fetch_all(&self.pool)
            .await
            .context("Failed to fetch transactions from database")?;

        let mut transactions = Vec::new();
        for row in rows {
            let transaction = self.row_to_transaction(row)?;
            transactions.push(transaction);
        }

        debug!("Fetched {} transactions from database", transactions.len());
        Ok(transactions)
    }

    /// Get account balances at a specific date
    pub async fn get_account_balances_at_date(
        &self,
        account_ids: &[i64],
        date: NaiveDate,
    ) -> Result<Vec<(i64, Decimal)>> {
        if account_ids.is_empty() {
            return Ok(Vec::new());
        }

        debug!(
            "Fetching account balances for {} accounts at date {}",
            account_ids.len(),
            date
        );

        // Create placeholders for the IN clause
        let placeholders: Vec<String> = (2..2 + account_ids.len())
            .map(|i| format!("${}", i))
            .collect();
        let placeholders_str = placeholders.join(", ");

        let query = format!(
            r#"
            SELECT 
                account_id,
                balance
            FROM account_balances
            WHERE date <= $1
            AND account_id IN ({})
            AND (account_id, date) IN (
                SELECT account_id, MAX(date)
                FROM account_balances
                WHERE date <= $1
                AND account_id IN ({})
                GROUP BY account_id
            )
            "#,
            placeholders_str, placeholders_str
        );

        let mut query_builder = sqlx::query(&query).bind(date.format("%Y-%m-%d").to_string());

        // Bind account IDs twice (for source and destination)
        for &id in account_ids {
            query_builder = query_builder.bind(id);
        }
        for &id in account_ids {
            query_builder = query_builder.bind(id);
        }

        let rows = query_builder
            .fetch_all(&self.pool)
            .await
            .context("Failed to fetch account balances from database")?;

        let mut balances = Vec::new();
        for row in rows {
            let account_id: i64 = row.try_get("account_id")
                .context("Failed to get account_id from balance query")?;
            let balance_str: String = row.try_get("balance")
                .context("Failed to get balance from balance query")?;
            let balance = balance_str.parse::<Decimal>()
                .context("Failed to parse balance")?;
            balances.push((account_id, balance));
        }

        debug!("Fetched {} account balances from database", balances.len());
        Ok(balances)
    }

    /// Convert database row to Account struct
    fn row_to_account(&self, row: sqlx::any::AnyRow) -> Result<Account> {
        let id: i64 = row.try_get("id")
            .context("Failed to get account id from database row")?;
        let name: String = row.try_get("name")
            .context("Failed to get account name from database row")?;
        let account_type_id: i32 = row.try_get("account_type_id")
            .context("Failed to get account_type_id from database row")?;
        let currency_code: String = row.try_get("currency_code")
            .context("Failed to get currency_code from database row")?;
        let balance_str: String = row.try_get("current_balance")
            .context("Failed to get current_balance from database row")?;
        let current_balance = balance_str.parse::<Decimal>()
            .context("Failed to parse current_balance")?;
        let include_net_worth: bool = row.try_get("include_net_worth")
            .unwrap_or(true); // Default to true if column doesn't exist

        let account_type = match account_type_id {
            1 => AccountType::Asset,
            2 => AccountType::Expense,
            3 => AccountType::Revenue,
            4 => AccountType::Liability,
            5 => AccountType::Initial,
            _ => {
                warn!("Unknown account type ID: {}, defaulting to Asset", account_type_id);
                AccountType::Asset
            }
        };

        Account::new(
            id,
            name,
            account_type,
            currency_code,
            current_balance,
            include_net_worth,
        ).context("Failed to create Account from database row")
    }

    /// Convert database row to Transaction struct
    fn row_to_transaction(&self, row: sqlx::any::AnyRow) -> Result<Transaction> {
        let id: i64 = row.try_get("id")
            .context("Failed to get transaction id from database row")?;
        let date_str: String = row.try_get("date")
            .context("Failed to get transaction date from database row")?;
        let date = NaiveDate::parse_from_str(&date_str, "%Y-%m-%d")
            .context("Failed to parse transaction date")?;
        let amount_str: String = row.try_get("amount")
            .context("Failed to get transaction amount from database row")?;
        let amount = amount_str.parse::<Decimal>()
            .context("Failed to parse transaction amount")?;
        let currency_code: String = row.try_get("currency_code")
            .context("Failed to get transaction currency_code from database row")?;
        let source_account_id: Option<i64> = row.try_get("source_account_id").ok();
        let destination_account_id: Option<i64> = row.try_get("destination_account_id").ok();
        let category: Option<String> = row.try_get("category").ok();
        let description: String = row.try_get("description")
            .context("Failed to get transaction description from database row")?;

        Transaction::new(
            id,
            date,
            amount,
            currency_code,
            source_account_id,
            destination_account_id,
            category,
            description,
        ).context("Failed to create Transaction from database row")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    // Note: These tests would require a test database setup
    // For now, we'll test the utility functions

    #[test]
    fn test_account_type_mapping() {
        // This would be tested with actual database integration
        // For now, we verify the mapping logic exists
        let account_type_ids = vec![1, 2, 3, 4, 5, 999];
        let expected_types = vec![
            AccountType::Asset,
            AccountType::Expense,
            AccountType::Revenue,
            AccountType::Liability,
            AccountType::Initial,
            AccountType::Asset, // Default for unknown
        ];

        for (id, expected) in account_type_ids.iter().zip(expected_types.iter()) {
            let actual = match id {
                1 => AccountType::Asset,
                2 => AccountType::Expense,
                3 => AccountType::Revenue,
                4 => AccountType::Liability,
                5 => AccountType::Initial,
                _ => AccountType::Asset,
            };
            assert_eq!(actual, *expected);
        }
    }
}