use anyhow::Result;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use std::collections::HashMap;
use tracing::{debug, warn};
use shared::{Account, AccountType, NetWorthPoint, Transaction};
use shared::currency::{Currency, CurrencyConverter};
use shared::errors::AppError;
use crate::data_source::traits::DataSource;
use super::account_filter::AccountFilter;
use super::date_range::DateRangeFilter;

/// Calculator for net worth calculations with account filtering and currency conversion
pub struct NetWorthCalculator<T: DataSource> {
    data_source: T,
    currency_converter: CurrencyConverter,
}

impl<T: DataSource> NetWorthCalculator<T> {
    /// Create a new NetWorthCalculator with the given data source
    pub fn new(data_source: T) -> Self {
        Self {
            data_source,
            currency_converter: CurrencyConverter::new(),
        }
    }

    /// Create a new NetWorthCalculator with custom currency converter
    pub fn with_currency_converter(data_source: T, currency_converter: CurrencyConverter) -> Self {
        Self {
            data_source,
            currency_converter,
        }
    }

    /// Calculate net worth for a specific date with account filtering
    pub async fn calculate_net_worth_at_date(
        &self,
        date: NaiveDate,
        account_filter: &AccountFilter,
        base_currency: &str,
    ) -> Result<NetWorthPoint> {
        debug!("Calculating net worth at date: {}", date);

        // Get filtered accounts
        let accounts = self.data_source.get_accounts().await?;
        debug!("Retrieved {} total accounts", accounts.len());

        let filtered_accounts = account_filter.filter_accounts(&accounts);
        debug!("After filtering, {} accounts remain", filtered_accounts.len());

        // Only include accounts that contribute to net worth
        let net_worth_accounts: Vec<&Account> = filtered_accounts
            .into_iter()
            .filter(|account| account.include_net_worth && account.is_asset_or_liability())
            .collect();

        debug!("Net worth contributing accounts: {} (filtered)", net_worth_accounts.len());

        if net_worth_accounts.is_empty() {
            debug!("No net worth accounts found, returning zero net worth");
            return Ok(NetWorthPoint::new(
                date,
                Decimal::ZERO,
                base_currency.to_string(),
                HashMap::new(),
            )?);
        }

        let account_ids: Vec<i64> = net_worth_accounts.iter().map(|a| a.id).collect();
        debug!("Fetching balances for accounts: {:?}", account_ids);

        // Get account balances at the specified date
        let balances = self.data_source
            .get_account_balances_at_date(&account_ids, date)
            .await?;

        debug!("Received {} balances from data source", balances.len());

        let mut account_breakdown = HashMap::new();
        let mut total_net_worth = Decimal::ZERO;
        let base_currency_enum = Currency::from_code(base_currency)?;

        // Calculate net worth by converting each account balance to base currency
        for (account_id, balance) in balances {
            debug!("Processing account {} with balance: {}", account_id, balance);

            if let Some(account) = net_worth_accounts.iter().find(|a| a.id == account_id) {
                debug!("Account {} details - Type: {:?}, Currency: {}, IncludeNetWorth: {}",
                       account.id, account.account_type, account.currency_code, account.include_net_worth);

                let account_currency = Currency::from_code(&account.currency_code)?;

                // Convert balance to base currency
                let converted_balance = match self.currency_converter
                    .convert(balance, &account_currency, &base_currency_enum) {
                        Ok(converted) => converted,
                        Err(e) => {
                            warn!("Currency conversion failed for account {}: {}. Using 1:1 fallback.", account_id, e);
                            balance
                        }
                    };

                debug!("Converted balance for account {} from {} to {}: {}",
                       account_id, account_currency.code(), base_currency_enum.code(), converted_balance);

                // For liability accounts, subtract from net worth (they reduce net worth)
                let contribution = match account.account_type {
                    AccountType::Asset => converted_balance,
                    AccountType::Liability => -converted_balance,
                    _ => Decimal::ZERO, // Should not happen due to filtering above
                };

                debug!("Account {} contributes {} to net worth", account_id, contribution);

                account_breakdown.insert(account_id, contribution);
                total_net_worth += contribution;
            }
        }

        debug!("Net worth calculation complete for {}: {}", date, total_net_worth);

        Ok(NetWorthPoint::new(date, total_net_worth, base_currency.to_string(), account_breakdown)?)
    }

    /// Generate a time series of net worth points over a date range
    pub async fn calculate_net_worth_time_series_old(
        &self,
        date_range_filter: &DateRangeFilter,
        account_filter: &AccountFilter,
        base_currency: &str,
    ) -> Result<Vec<NetWorthPoint>> {
        debug!("Generating net worth time series for date range");
        let dates = date_range_filter.generate_date_series()?;
        debug!("Generated {} dates in series", dates.len());

        let mut net_worth_points = Vec::new();

        for date in dates {
            debug!("Calculating net worth for date: {}", date);
            let point = self.calculate_net_worth_at_date(date, account_filter, base_currency).await?;
            debug!("Net worth for {}: {}", date, point.value);
            net_worth_points.push(point);
        }

        debug!("Generated {} net worth points", net_worth_points.len());

        Ok(net_worth_points)
    }

    /// Generate a time series of net worth points over a date range
    pub async fn calculate_net_worth_time_series(
        &self,
        date_range_filter: &DateRangeFilter,
        account_filter: &AccountFilter,
        base_currency: &str,
    ) -> Result<Vec<NetWorthPoint>> {
        debug!("Generating net worth time series for date range");

        // Limit the number of points to prevent timeouts
        // For now, we'll limit to a maximum of 30 points (1 month with daily granularity)
        let max_points = 30;

        let dates = date_range_filter.generate_date_series()?;
        debug!("Generated {} dates in series", dates.len());

        // Limit the number of dates to prevent timeouts
        let limited_dates: Vec<NaiveDate> = if dates.len() > max_points {
            debug!("Limiting {} dates to {} maximum points", dates.len(), max_points);
            // Take the first and last dates, plus some intermediate dates to maintain trend representation
            let step = (dates.len() as f64 / max_points as f64).ceil() as usize;
            let mut selected_dates = Vec::new();

            // Always include start date
            if !dates.is_empty() {
                selected_dates.push(dates[0]);
            }

            // Include intermediate dates
            for i in (1..dates.len()).step_by(step) {
                if i < dates.len() {
                    selected_dates.push(dates[i]);
                }
            }

            // Always include end date if different from start
            if !dates.is_empty() && dates.last() != dates.first() {
                selected_dates.push(*dates.last().unwrap());
            }

            // Remove duplicates and sort
            let mut unique_dates: std::collections::HashSet<_> = selected_dates.into_iter().collect();
            let mut sorted_dates: Vec<_> = unique_dates.into_iter().collect();
            sorted_dates.sort();

            debug!("After limiting, {} dates will be processed", sorted_dates.len());
            sorted_dates
        } else {
            dates
        };

        let mut net_worth_points = Vec::new();

        for date in limited_dates {
            debug!("Calculating net worth for date: {}", date);
            let point = self.calculate_net_worth_at_date(date, account_filter, base_currency).await?;
            debug!("Net worth for {}: {}", date, point.value);
            net_worth_points.push(point);
        }

        debug!("Generated {} net worth points", net_worth_points.len());

        Ok(net_worth_points)
    }

    /// Calculate net worth change between two dates
    pub async fn calculate_net_worth_change(
        &self,
        start_date: NaiveDate,
        end_date: NaiveDate,
        account_filter: &AccountFilter,
        base_currency: &str,
    ) -> Result<(NetWorthPoint, NetWorthPoint, Decimal)> {
        debug!("Calculating net worth change from {} to {}", start_date, end_date);
        let start_point = self.calculate_net_worth_at_date(start_date, account_filter, base_currency).await?;
        let end_point = self.calculate_net_worth_at_date(end_date, account_filter, base_currency).await?;
        let change = end_point.value - start_point.value;

        debug!("Net worth change: {} (from {} to {})", change, start_point.value, end_point.value);

        Ok((start_point, end_point, change))
    }

    /// Get the underlying data source
    pub fn data_source(&self) -> &T {
        &self.data_source
    }

    /// Get a mutable reference to the currency converter
    pub fn currency_converter_mut(&mut self) -> &mut CurrencyConverter {
        &mut self.currency_converter
    }

    /// Get a reference to the currency converter
    pub fn currency_converter(&self) -> &CurrencyConverter {
        &self.currency_converter
    }
}

// ... rest of the file remains unchanged ...
mod tests {
    use super::*;
    use async_trait::async_trait;
    use chrono::NaiveDate;
    use shared::{Account, AccountType};
    use shared::currency::Currency;

    // Mock data source for testing
    struct MockDataSource {
        accounts: Vec<Account>,
        balances: HashMap<(i64, NaiveDate), Decimal>,
    }

    impl MockDataSource {
        fn new() -> Self {
            let mut accounts = Vec::new();
            let mut balances = HashMap::new();

            // Create test accounts
            accounts.push(Account::new(
                1,
                "Checking Account".to_string(),
                AccountType::Asset,
                "USD".to_string(),
                Decimal::new(1000, 0),
                true,
            ).unwrap());

            accounts.push(Account::new(
                2,
                "Savings Account".to_string(),
                AccountType::Asset,
                "USD".to_string(),
                Decimal::new(5000, 0),
                true,
            ).unwrap());

            accounts.push(Account::new(
                3,
                "Credit Card".to_string(),
                AccountType::Liability,
                "USD".to_string(),
                Decimal::new(500, 0),
                true,
            ).unwrap());

            // Set up test balances
            let test_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
            balances.insert((1, test_date), Decimal::new(1000, 0));
            balances.insert((2, test_date), Decimal::new(5000, 0));
            balances.insert((3, test_date), Decimal::new(500, 0));

            Self { accounts, balances }
        }
    }

    #[async_trait]
    impl DataSource for MockDataSource {
        async fn test_connection(&self) -> Result<()> {
            Ok(())
        }

        fn source_name(&self) -> &'static str {
            "MockDataSource"
        }

        async fn is_available(&self) -> bool {
            true
        }

        async fn get_accounts(&self) -> Result<Vec<Account>> {
            Ok(self.accounts.clone())
        }

        async fn get_accounts_by_ids(&self, account_ids: &[i64]) -> Result<Vec<Account>> {
            Ok(self.accounts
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
            Ok(Vec::new())
        }

        async fn get_account_balances_at_date(
            &self,
            account_ids: &[i64],
            date: NaiveDate,
        ) -> Result<Vec<(i64, Decimal)>> {
            let mut result = Vec::new();
            for &account_id in account_ids {
                if let Some(&balance) = self.balances.get(&(account_id, date)) {
                    result.push((account_id, balance));
                }
            }
            Ok(result)
        }
    }

    #[tokio::test]
    async fn test_net_worth_calculation() {
        let data_source = MockDataSource::new();
        let calculator = NetWorthCalculator::new(data_source);
        let account_filter = AccountFilter::new();
        let test_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();

        let result = calculator
            .calculate_net_worth_at_date(test_date, &account_filter, "USD")
            .await
            .unwrap();

        // Net worth should be: Assets (1000 + 5000) - Liabilities (500) = 5500
        assert_eq!(result.value, Decimal::new(5500, 0));
        assert_eq!(result.currency_code, "USD");
        assert_eq!(result.date, test_date);
        assert_eq!(result.account_breakdown.len(), 3);
    }

    #[tokio::test]
    async fn test_net_worth_with_filtered_accounts() {
        let data_source = MockDataSource::new();
        let calculator = NetWorthCalculator::new(data_source);
        let mut account_filter = AccountFilter::new();
        account_filter.select_accounts(&[1, 2]); // Only checking and savings, no credit card
        let test_date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();

        let result = calculator
            .calculate_net_worth_at_date(test_date, &account_filter, "USD")
            .await
            .unwrap();

        // Net worth should be: Assets (1000 + 5000) = 6000 (no liability included)
        assert_eq!(result.value, Decimal::new(6000, 0));
        assert_eq!(result.account_breakdown.len(), 2);
    }
}
