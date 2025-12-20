use chrono::{NaiveDate, Datelike};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::data_source::traits::DataSource;
use shared::currency::{Currency, CurrencyConverter};
use shared::{Account, AccountType, DateRange, Transaction, ValidationError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomeExpensesPoint {
    pub date: NaiveDate,
    pub income: Decimal,
    pub expenses: Decimal,
    pub net: Decimal,
    pub currency_code: String,
}

impl IncomeExpensesPoint {
    pub fn new(
        date: NaiveDate,
        income: Decimal,
        expenses: Decimal,
        currency_code: String,
    ) -> Self {
        let net = income - expenses;
        IncomeExpensesPoint {
            date,
            income,
            expenses,
            net,
            currency_code,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomeExpensesReport {
    pub data_points: Vec<IncomeExpensesPoint>,
    pub total_income: Decimal,
    pub total_expenses: Decimal,
    pub net_total: Decimal,
    pub currency_code: String,
    pub date_range: DateRange,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendAnalysis {
    pub income_trend: TrendDirection,
    pub expense_trend: TrendDirection,
    pub net_trend: TrendDirection,
    pub income_change_percent: Decimal,
    pub expense_change_percent: Decimal,
    pub net_change_percent: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TrendDirection {
    Increasing,
    Decreasing,
    Stable,
}

pub struct IncomeExpensesCalculator<T: DataSource> {
    data_source: T,
    currency_converter: CurrencyConverter,
}

impl<T: DataSource> IncomeExpensesCalculator<T> {
    pub fn new(data_source: T) -> Self {
        Self {
            data_source,
            currency_converter: CurrencyConverter::new(),
        }
    }

    /// Generate income vs expenses report for selected accounts over a date range
    pub async fn generate_report(
        &self,
        selected_accounts: &[i64],
        date_range: &DateRange,
        base_currency: &str,
    ) -> Result<IncomeExpensesReport, ValidationError> {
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

        // Categorize transactions by type and group by month
        let mut monthly_data: HashMap<NaiveDate, (Decimal, Decimal)> = HashMap::new();
        let mut total_income = Decimal::ZERO;
        let mut total_expenses = Decimal::ZERO;

        let base_currency_enum = match Currency::from_code(base_currency) {
            Ok(c) => c,
            Err(_) => Currency::USD,
        };

        for transaction in &transactions {
            let month_start = NaiveDate::from_ymd_opt(
                transaction.date.year(),
                transaction.date.month(),
                1,
            ).unwrap();

            let (income_delta, expense_delta) = self.categorize_transaction(
                transaction,
                &selected_account_map,
                &base_currency_enum,
            );

            let entry = monthly_data.entry(month_start).or_insert((Decimal::ZERO, Decimal::ZERO));
            entry.0 += income_delta;
            entry.1 += expense_delta;

            total_income += income_delta;
            total_expenses += expense_delta;
        }

        // Convert to sorted data points
        let mut data_points: Vec<IncomeExpensesPoint> = monthly_data
            .into_iter()
            .map(|(date, (income, expenses))| {
                IncomeExpensesPoint::new(date, income, expenses, base_currency.to_string())
            })
            .collect();

        data_points.sort_by(|a, b| a.date.cmp(&b.date));

        let net_total = total_income - total_expenses;

        Ok(IncomeExpensesReport {
            data_points,
            total_income,
            total_expenses,
            net_total,
            currency_code: base_currency.to_string(),
            date_range: date_range.clone(),
        })
    }

    /// Analyze trends in income and expenses over time
    pub fn analyze_trends(&self, report: &IncomeExpensesReport) -> Option<TrendAnalysis> {
        if report.data_points.len() < 2 {
            return None;
        }

        let first_point = &report.data_points[0];
        let last_point = &report.data_points[report.data_points.len() - 1];

        let income_change = if first_point.income != Decimal::ZERO {
            ((last_point.income - first_point.income) / first_point.income) * Decimal::from(100)
        } else {
            Decimal::ZERO
        };

        let expense_change = if first_point.expenses != Decimal::ZERO {
            ((last_point.expenses - first_point.expenses) / first_point.expenses) * Decimal::from(100)
        } else {
            Decimal::ZERO
        };

        let net_change = if first_point.net != Decimal::ZERO {
            ((last_point.net - first_point.net) / first_point.net) * Decimal::from(100)
        } else {
            Decimal::ZERO
        };

        let threshold = Decimal::from_f32_retain(5.0).unwrap(); // 5% threshold for "stable"

        Some(TrendAnalysis {
            income_trend: self.determine_trend(income_change, threshold),
            expense_trend: self.determine_trend(expense_change, threshold),
            net_trend: self.determine_trend(net_change, threshold),
            income_change_percent: income_change,
            expense_change_percent: expense_change,
            net_change_percent: net_change,
        })
    }

    /// Categorize a transaction as income or expense based on account types
    fn categorize_transaction(
        &self,
        transaction: &Transaction,
        selected_accounts: &HashMap<i64, &Account>,
        base_currency: &Currency,
    ) -> (Decimal, Decimal) {
        let mut income = Decimal::ZERO;
        let mut expense = Decimal::ZERO;

        // Convert transaction amount to base currency if needed
        let transaction_currency = match Currency::from_code(&transaction.currency_code) {
            Ok(c) => c,
            Err(_) => Currency::USD, // Fallback
        };

        let amount = if &transaction_currency == base_currency {
            transaction.amount.abs()
        } else {
            match self.currency_converter.convert(transaction.amount.abs(), &transaction_currency, base_currency) {
                Ok(converted) => converted,
                Err(_) => transaction.amount.abs(), // Fallback to 1:1 if conversion fails
            }
        };

        // Check source account (money leaving)
        if let Some(source_id) = transaction.source_account_id {
            if let Some(source_account) = selected_accounts.get(&source_id) {
                match source_account.account_type {
                    AccountType::Asset => {
                        // Money leaving asset account is an expense
                        expense += amount;
                    }
                    AccountType::Revenue => {
                        // Money leaving revenue account (refund/return) reduces income
                        income -= amount;
                    }
                    _ => {}
                }
            }
        }

        // Check destination account (money entering)
        if let Some(dest_id) = transaction.destination_account_id {
            if let Some(dest_account) = selected_accounts.get(&dest_id) {
                match dest_account.account_type {
                    AccountType::Asset => {
                        // Money entering asset account is income
                        income += amount;
                    }
                    AccountType::Expense => {
                        // Money entering expense account is an expense
                        expense += amount;
                    }
                    _ => {}
                }
            }
        }

        (income, expense)
    }

    fn determine_trend(&self, change_percent: Decimal, threshold: Decimal) -> TrendDirection {
        if change_percent > threshold {
            TrendDirection::Increasing
        } else if change_percent < -threshold {
            TrendDirection::Decreasing
        } else {
            TrendDirection::Stable
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use rust_decimal_macros::dec;

    #[test]
    fn test_income_expenses_point_creation() {
        let date = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let point = IncomeExpensesPoint::new(
            date,
            dec!(1000.00),
            dec!(800.00),
            "USD".to_string(),
        );

        assert_eq!(point.date, date);
        assert_eq!(point.income, dec!(1000.00));
        assert_eq!(point.expenses, dec!(800.00));
        assert_eq!(point.net, dec!(200.00));
        assert_eq!(point.currency_code, "USD");
    }

    // Note: This test would need a proper mock data source implementation
    // #[test]
    // fn test_trend_direction_determination() {
    //     let calculator = IncomeExpensesCalculator {
    //         data_source: (), // Mock data source for testing
    //     };

    //     let threshold = dec!(5.0);

    //     assert!(matches!(
    //         calculator.determine_trend(dec!(10.0), threshold),
    //         TrendDirection::Increasing
    //     ));

    //     assert!(matches!(
    //         calculator.determine_trend(dec!(-10.0), threshold),
    //         TrendDirection::Decreasing
    //     ));

    //     assert!(matches!(
    //         calculator.determine_trend(dec!(2.0), threshold),
    //         TrendDirection::Stable
    //     ));
    // }
}
