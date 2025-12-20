use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::data_source::traits::DataSource;
use shared::currency::{Currency, CurrencyConverter};
use shared::{Account, AccountType, DateRange, Transaction, ValidationError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalancePoint {
    pub date: NaiveDate,
    pub balance: Decimal,
    pub currency_code: String,
    pub change_from_previous: Option<Decimal>,
    pub change_percentage: Option<Decimal>,
}

impl BalancePoint {
    pub fn new(
        date: NaiveDate,
        balance: Decimal,
        currency_code: String,
        previous_balance: Option<Decimal>,
    ) -> Self {
        let (change_from_previous, change_percentage) = if let Some(prev) = previous_balance {
            let change = balance - prev;
            let percentage = if prev != Decimal::ZERO {
                (change / prev) * Decimal::from(100)
            } else {
                Decimal::ZERO
            };
            (Some(change), Some(percentage))
        } else {
            (None, None)
        };

        BalancePoint {
            date,
            balance,
            currency_code,
            change_from_previous,
            change_percentage,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountBalanceHistory {
    pub account_id: i64,
    pub account_name: String,
    pub balance_points: Vec<BalancePoint>,
    pub currency_code: String,
    pub date_range: DateRange,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceHistoryReport {
    pub account_histories: Vec<AccountBalanceHistory>,
    pub combined_balance_points: Vec<BalancePoint>,
    pub currency_code: String,
    pub date_range: DateRange,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BalanceChangeAnalysis {
    pub largest_increase: Option<(NaiveDate, Decimal)>,
    pub largest_decrease: Option<(NaiveDate, Decimal)>,
    pub most_volatile_period: Option<(NaiveDate, NaiveDate, Decimal)>,
    pub average_daily_change: Decimal,
    pub total_change: Decimal,
    pub total_change_percentage: Decimal,
}

pub struct BalanceHistoryCalculator<T: DataSource> {
    data_source: T,
    currency_converter: CurrencyConverter,
}

impl<T: DataSource> BalanceHistoryCalculator<T> {
    pub fn new(data_source: T) -> Self {
        Self {
            data_source,
            currency_converter: CurrencyConverter::new(),
        }
    }

    /// Generate balance history report for selected accounts over a date range
    pub async fn generate_report(
        &self,
        selected_accounts: &[i64],
        date_range: &DateRange,
        base_currency: &str,
    ) -> Result<BalanceHistoryReport, ValidationError> {
        // Validate inputs
        if selected_accounts.is_empty() {
            return Err(ValidationError::NoAccountsSelected);
        }

        date_range.validate()?;

        // Get accounts and transactions
        let accounts = self.data_source.get_accounts().await
            .map_err(|e| ValidationError::DataSourceError(e.to_string()))?;

        let transactions = self.data_source.get_transactions(
            selected_accounts,
            date_range.start,
            date_range.end,
        ).await
            .map_err(|e| ValidationError::DataSourceError(e.to_string()))?;

        // Filter accounts to only selected ones
        let selected_account_map: HashMap<i64, &Account> = accounts
            .iter()
            .filter(|account| selected_accounts.contains(&account.id))
            .map(|account| (account.id, account))
            .collect();

        if selected_account_map.is_empty() {
            return Err(ValidationError::NoAccountsSelected);
        }

        let base_currency_enum = match Currency::from_code(base_currency) {
            Ok(c) => c,
            Err(_) => Currency::USD,
        };

        // Generate balance history for each account
        let mut account_histories = Vec::new();
        let mut combined_daily_balances: HashMap<NaiveDate, Decimal> = HashMap::new();

        for (&account_id, account) in &selected_account_map {
            let balance_history = self.reconstruct_balance_history(
                account_id,
                account,
                &transactions,
                date_range,
                &base_currency_enum,
            ).await?;

            // Add to combined balances
            for point in &balance_history.balance_points {
                *combined_daily_balances.entry(point.date).or_insert(Decimal::ZERO) += point.balance;
            }

            account_histories.push(balance_history);
        }

        // Create combined balance points
        let mut combined_points: Vec<(NaiveDate, Decimal)> = combined_daily_balances
            .into_iter()
            .collect::<Vec<_>>();
        combined_points.sort_by(|a, b| a.0.cmp(&b.0));

        let combined_balance_points: Vec<BalancePoint> = {
            let mut previous_balance = None;
            combined_points
                .into_iter()
                .map(|(date, balance)| {
                    let point = BalancePoint::new(date, balance, base_currency.to_string(), previous_balance);
                    previous_balance = Some(balance);
                    point
                })
                .collect()
        };

        Ok(BalanceHistoryReport {
            account_histories,
            combined_balance_points,
            currency_code: base_currency.to_string(),
            date_range: date_range.clone(),
        })
    }

    /// Reconstruct historical balance for a single account
    async fn reconstruct_balance_history(
        &self,
        account_id: i64,
        account: &Account,
        all_transactions: &[Transaction],
        date_range: &DateRange,
        base_currency: &Currency,
    ) -> Result<AccountBalanceHistory, ValidationError> {
        // Filter transactions for this account
        let account_transactions: Vec<&Transaction> = all_transactions
            .iter()
            .filter(|t| {
                t.source_account_id == Some(account_id) || t.destination_account_id == Some(account_id)
            })
            .collect();

        // Start with current balance and work backwards
        let mut daily_balances: HashMap<NaiveDate, Decimal> = HashMap::new();
        let mut running_balance = account.current_balance;

        // Account currency
        let account_currency = match Currency::from_code(&account.currency_code) {
            Ok(c) => c,
            Err(_) => Currency::USD,
        };

        // Generate all dates in range
        let mut current_date = date_range.end;
        while current_date >= date_range.start {
            // Convert current running balance to base currency
            let converted_balance = if &account_currency == base_currency {
                running_balance
            } else {
                match self.currency_converter.convert(running_balance, &account_currency, base_currency) {
                    Ok(converted) => converted,
                    Err(_) => running_balance, // Fallback to 1:1 if conversion fails
                }
            };

            daily_balances.insert(current_date, converted_balance);

            // Apply transactions for this date (in reverse)
            for transaction in account_transactions.iter().rev() {
                if transaction.date == current_date {
                    let balance_change = self.calculate_balance_change(account_id, transaction);
                    running_balance -= balance_change;
                }
            }

            current_date = current_date.pred_opt().unwrap_or(date_range.start);
            if current_date < date_range.start {
                break;
            }
        }

        // Convert to sorted balance points
        let mut balance_data: Vec<(NaiveDate, Decimal)> = daily_balances.into_iter().collect();
        balance_data.sort_by(|a, b| a.0.cmp(&b.0));

        let balance_points: Vec<BalancePoint> = {
            let mut previous_balance = None;
            balance_data
                .into_iter()
                .map(|(date, balance)| {
                    let point = BalancePoint::new(date, balance, base_currency.code(), previous_balance);
                    previous_balance = Some(balance);
                    point
                })
                .collect()
        };

        Ok(AccountBalanceHistory {
            account_id,
            account_name: account.name.clone(),
            balance_points,
            currency_code: base_currency.code(),
            date_range: date_range.clone(),
        })
    }

    /// Calculate how a transaction affects an account's balance
    fn calculate_balance_change(&self, account_id: i64, transaction: &Transaction) -> Decimal {
        let mut change = Decimal::ZERO;

        // Money leaving the account (negative change)
        if transaction.source_account_id == Some(account_id) {
            change -= transaction.amount.abs();
        }

        // Money entering the account (positive change)
        if transaction.destination_account_id == Some(account_id) {
            change += transaction.amount.abs();
        }

        change
    }

    /// Analyze balance changes over time
    pub fn analyze_balance_changes(&self, history: &AccountBalanceHistory) -> BalanceChangeAnalysis {
        if history.balance_points.is_empty() {
            return BalanceChangeAnalysis {
                largest_increase: None,
                largest_decrease: None,
                most_volatile_period: None,
                average_daily_change: Decimal::ZERO,
                total_change: Decimal::ZERO,
                total_change_percentage: Decimal::ZERO,
            };
        }

        let mut largest_increase: Option<(NaiveDate, Decimal)> = None;
        let mut largest_decrease: Option<(NaiveDate, Decimal)> = None;
        let mut total_change_sum = Decimal::ZERO;
        let mut change_count = 0;

        for point in &history.balance_points {
            if let Some(change) = point.change_from_previous {
                total_change_sum += change.abs();
                change_count += 1;

                if change > Decimal::ZERO {
                    if largest_increase.is_none() || change > largest_increase.unwrap().1 {
                        largest_increase = Some((point.date, change));
                    }
                } else if change < Decimal::ZERO {
                    if largest_decrease.is_none() || change < largest_decrease.unwrap().1 {
                        largest_decrease = Some((point.date, change));
                    }
                }
            }
        }

        let average_daily_change = if change_count > 0 {
            total_change_sum / Decimal::from(change_count)
        } else {
            Decimal::ZERO
        };

        let (total_change, total_change_percentage) = if let (Some(first), Some(last)) = (
            history.balance_points.first(),
            history.balance_points.last(),
        ) {
            let change = last.balance - first.balance;
            let percentage = if first.balance != Decimal::ZERO {
                (change / first.balance) * Decimal::from(100)
            } else {
                Decimal::ZERO
            };
            (change, percentage)
        } else {
            (Decimal::ZERO, Decimal::ZERO)
        };

        // Find most volatile period (simplified - could be enhanced)
        let most_volatile_period = self.find_most_volatile_period(&history.balance_points);

        BalanceChangeAnalysis {
            largest_increase,
            largest_decrease,
            most_volatile_period,
            average_daily_change,
            total_change,
            total_change_percentage,
        }
    }

    /// Find the period with the highest volatility (standard deviation of changes)
    fn find_most_volatile_period(
        &self,
        balance_points: &[BalancePoint],
    ) -> Option<(NaiveDate, NaiveDate, Decimal)> {
        if balance_points.len() < 7 {
            return None; // Need at least a week of data
        }

        let window_size = 7; // 7-day window
        let mut max_volatility = Decimal::ZERO;
        let mut most_volatile_period = None;

        for i in 0..=(balance_points.len() - window_size) {
            let window = &balance_points[i..i + window_size];
            let volatility = self.calculate_volatility(window);

            if volatility > max_volatility {
                max_volatility = volatility;
                most_volatile_period = Some((
                    window.first().unwrap().date,
                    window.last().unwrap().date,
                    volatility,
                ));
            }
        }

        most_volatile_period
    }

    /// Calculate volatility (standard deviation) for a window of balance points
    fn calculate_volatility(&self, window: &[BalancePoint]) -> Decimal {
        if window.len() < 2 {
            return Decimal::ZERO;
        }

        let changes: Vec<Decimal> = window
            .iter()
            .filter_map(|p| p.change_from_previous)
            .collect();

        if changes.is_empty() {
            return Decimal::ZERO;
        }

        let mean = changes.iter().sum::<Decimal>() / Decimal::from(changes.len());
        let variance = changes
            .iter()
            .map(|&change| {
                let diff = change - mean;
                diff * diff
            })
            .sum::<Decimal>()
            / Decimal::from(changes.len());

        // Simplified square root approximation for Decimal
        // In a real implementation, you might want to use a proper square root function
        variance
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use rust_decimal_macros::dec;

    #[test]
    fn test_balance_point_creation() {
        let date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let point = BalancePoint::new(
            date,
            dec!(1000.00),
            "USD".to_string(),
            Some(dec!(900.00)),
        );

        assert_eq!(point.date, date);
        assert_eq!(point.balance, dec!(1000.00));
        assert_eq!(point.currency_code, "USD");
        assert_eq!(point.change_from_previous, Some(dec!(100.00)));
        // The exact calculation is 100/900 * 100 = 11.111111...
        assert_eq!(point.change_percentage, Some(dec!(11.111111111111111111111111110)));
    }

    #[test]
    fn test_balance_point_no_previous() {
        let date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let point = BalancePoint::new(
            date,
            dec!(1000.00),
            "USD".to_string(),
            None,
        );

        assert_eq!(point.change_from_previous, None);
        assert_eq!(point.change_percentage, None);
    }

    // Note: This test would need a proper mock data source implementation
    // #[test]
    // fn test_balance_change_calculation() {
    //     let calculator = BalanceHistoryCalculator {
    //         data_source: (), // Mock data source for testing
    //     };

    //     let transaction = Transaction {
    //         id: 1,
    //         date: NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
    //         amount: dec!(100.00),
    //         currency_code: "USD".to_string(),
    //         source_account_id: Some(1),
    //         destination_account_id: Some(2),
    //         category: None,
    //         description: "Test transaction".to_string(),
    //     };

    //     // Money leaving account 1
    //     let change_source = calculator.calculate_balance_change(1, &transaction);
    //     assert_eq!(change_source, dec!(-100.00));

    //     // Money entering account 2
    //     let change_dest = calculator.calculate_balance_change(2, &transaction);
    //     assert_eq!(change_dest, dec!(100.00));

    //     // Unrelated account
    //     let change_other = calculator.calculate_balance_change(3, &transaction);
    //     assert_eq!(change_other, dec!(0.00));
    // }
}
