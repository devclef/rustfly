use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::data_source::traits::DataSource;
use shared::currency::{Currency, CurrencyConverter};
use shared::{Account, AccountType, DateRange, Transaction, ValidationError};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryData {
    pub category: String,
    pub amount: Decimal,
    pub percentage: Decimal,
    pub transaction_count: u32,
    pub currency_code: String,
}

impl CategoryData {
    pub fn new(
        category: String,
        amount: Decimal,
        percentage: Decimal,
        transaction_count: u32,
        currency_code: String,
    ) -> Self {
        CategoryData {
            category,
            amount,
            percentage,
            transaction_count,
            currency_code,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryBreakdownReport {
    pub categories: Vec<CategoryData>,
    pub total_amount: Decimal,
    pub currency_code: String,
    pub date_range: DateRange,
    pub breakdown_type: BreakdownType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BreakdownType {
    Expenses,
    Income,
    Both,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabularReportRow {
    pub category: String,
    pub amount: String,
    pub percentage: String,
    pub transaction_count: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabularReport {
    pub headers: Vec<String>,
    pub rows: Vec<TabularReportRow>,
    pub total_row: TabularReportRow,
}

pub struct CategoryBreakdownCalculator<T: DataSource> {
    data_source: T,
    currency_converter: CurrencyConverter,
}

impl<T: DataSource> CategoryBreakdownCalculator<T> {
    pub fn new(data_source: T) -> Self {
        Self {
            data_source,
            currency_converter: CurrencyConverter::new(),
        }
    }

    /// Generate category breakdown report for selected accounts over a date range
    pub async fn generate_report(
        &self,
        selected_accounts: &[i64],
        date_range: &DateRange,
        base_currency: &str,
        breakdown_type: BreakdownType,
    ) -> Result<CategoryBreakdownReport, ValidationError> {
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

        // Aggregate transactions by category
        let mut category_aggregation: HashMap<String, (Decimal, u32)> = HashMap::new();

        let base_currency_enum = match Currency::from_code(base_currency) {
            Ok(c) => c,
            Err(_) => Currency::USD,
        };

        for transaction in &transactions {
            if let Some(amount) = self.get_transaction_amount_for_breakdown(
                transaction,
                &selected_account_map,
                &breakdown_type,
                &base_currency_enum,
            ) {
                let category = transaction.category
                    .as_ref()
                    .unwrap_or(&"Uncategorized".to_string())
                    .clone();

                let entry = category_aggregation.entry(category).or_insert((Decimal::ZERO, 0));
                entry.0 += amount;
                entry.1 += 1;
            }
        }

        // Calculate total amount for percentage calculations
        let total_amount: Decimal = category_aggregation.values().map(|(amount, _)| *amount).sum();

        // Convert to CategoryData with percentages
        let mut categories: Vec<CategoryData> = category_aggregation
            .into_iter()
            .map(|(category, (amount, count))| {
                let percentage = if total_amount != Decimal::ZERO {
                    (amount / total_amount) * Decimal::from(100)
                } else {
                    Decimal::ZERO
                };

                CategoryData::new(
                    category,
                    amount,
                    percentage,
                    count,
                    base_currency.to_string(),
                )
            })
            .collect();

        // Sort by amount descending
        categories.sort_by(|a, b| b.amount.cmp(&a.amount));

        Ok(CategoryBreakdownReport {
            categories,
            total_amount,
            currency_code: base_currency.to_string(),
            date_range: date_range.clone(),
            breakdown_type,
        })
    }

    /// Generate pie chart data suitable for frontend visualization
    pub fn generate_pie_chart_data(&self, report: &CategoryBreakdownReport) -> Vec<(String, f64)> {
        report
            .categories
            .iter()
            .map(|category| {
                let percentage = category.percentage.to_string().parse::<f64>().unwrap_or(0.0);
                (category.category.clone(), percentage)
            })
            .collect()
    }

    /// Generate tabular report format for display or export
    pub fn generate_tabular_report(&self, report: &CategoryBreakdownReport) -> TabularReport {
        let headers = vec![
            "Category".to_string(),
            "Amount".to_string(),
            "Percentage".to_string(),
            "Transactions".to_string(),
        ];

        let rows: Vec<TabularReportRow> = report
            .categories
            .iter()
            .map(|category| TabularReportRow {
                category: category.category.clone(),
                amount: self.format_currency(category.amount, &category.currency_code),
                percentage: format!("{:.2}%", category.percentage),
                transaction_count: category.transaction_count.to_string(),
            })
            .collect();

        let total_transactions: u32 = report.categories.iter().map(|c| c.transaction_count).sum();

        let total_row = TabularReportRow {
            category: "Total".to_string(),
            amount: self.format_currency(report.total_amount, &report.currency_code),
            percentage: "100.00%".to_string(),
            transaction_count: total_transactions.to_string(),
        };

        TabularReport {
            headers,
            rows,
            total_row,
        }
    }

    /// Get the amount from a transaction that should be included in the breakdown
    fn get_transaction_amount_for_breakdown(
        &self,
        transaction: &Transaction,
        selected_accounts: &HashMap<i64, &Account>,
        breakdown_type: &BreakdownType,
        base_currency: &Currency,
    ) -> Option<Decimal> {
        let mut amount = Decimal::ZERO;
        let mut is_expense = false;
        let mut is_income = false;

        // Convert transaction amount to base currency if needed
        let transaction_currency = match Currency::from_code(&transaction.currency_code) {
            Ok(c) => c,
            Err(_) => Currency::USD, // Fallback
        };

        let transaction_amount = if &transaction_currency == base_currency {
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
                        amount = transaction_amount;
                        is_expense = true;
                    }
                    AccountType::Revenue => {
                        // Money leaving revenue account (refund/return) reduces income
                        amount = transaction_amount;
                        is_income = true;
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
                        amount = transaction_amount;
                        is_income = true;
                    }
                    AccountType::Expense => {
                        // Money entering expense account is an expense
                        amount = transaction_amount;
                        is_expense = true;
                    }
                    _ => {}
                }
            }
        }

        // Return amount based on breakdown type
        match breakdown_type {
            BreakdownType::Expenses if is_expense => Some(amount),
            BreakdownType::Income if is_income => Some(amount),
            BreakdownType::Both if is_expense || is_income => Some(amount),
            _ => None,
        }
    }

    /// Format currency amount for display
    fn format_currency(&self, amount: Decimal, currency_code: &str) -> String {
        format!("{} {:.2}", currency_code, amount)
    }

    /// Group small categories into "Other" category for cleaner visualization
    pub fn consolidate_small_categories(
        &self,
        report: CategoryBreakdownReport,
        min_percentage: Decimal,
    ) -> CategoryBreakdownReport {
        let mut large_categories = Vec::new();
        let mut other_amount = Decimal::ZERO;
        let mut other_count = 0;

        for category in report.categories {
            if category.percentage >= min_percentage {
                large_categories.push(category);
            } else {
                other_amount += category.amount;
                other_count += category.transaction_count;
            }
        }

        // Add "Other" category if there are small categories
        if other_amount > Decimal::ZERO {
            let other_percentage = if report.total_amount != Decimal::ZERO {
                (other_amount / report.total_amount) * Decimal::from(100)
            } else {
                Decimal::ZERO
            };

            large_categories.push(CategoryData::new(
                "Other".to_string(),
                other_amount,
                other_percentage,
                other_count,
                report.currency_code.clone(),
            ));
        }

        // Sort again by amount
        large_categories.sort_by(|a, b| b.amount.cmp(&a.amount));

        CategoryBreakdownReport {
            categories: large_categories,
            ..report
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    use rust_decimal_macros::dec;

    #[test]
    fn test_category_data_creation() {
        let category_data = CategoryData::new(
            "Food".to_string(),
            dec!(500.00),
            dec!(25.0),
            10,
            "USD".to_string(),
        );

        assert_eq!(category_data.category, "Food");
        assert_eq!(category_data.amount, dec!(500.00));
        assert_eq!(category_data.percentage, dec!(25.0));
        assert_eq!(category_data.transaction_count, 10);
        assert_eq!(category_data.currency_code, "USD");
    }

    // Note: These tests would need a proper mock data source implementation
    // #[test]
    // fn test_pie_chart_data_generation() {
    //     let calculator = CategoryBreakdownCalculator {
    //         data_source: (), // Mock data source for testing
    //     };

    //     let categories = vec![
    //         CategoryData::new("Food".to_string(), dec!(500.00), dec!(50.0), 10, "USD".to_string()),
    //         CategoryData::new("Transport".to_string(), dec!(300.00), dec!(30.0), 5, "USD".to_string()),
    //         CategoryData::new("Entertainment".to_string(), dec!(200.00), dec!(20.0), 3, "USD".to_string()),
    //     ];

    //     let report = CategoryBreakdownReport {
    //         categories,
    //         total_amount: dec!(1000.00),
    //         currency_code: "USD".to_string(),
    //         date_range: DateRange::new(
    //             NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(),
    //             NaiveDate::from_ymd_opt(2024, 1, 31).unwrap(),
    //         ).unwrap(),
    //         breakdown_type: BreakdownType::Expenses,
    //     };

    //     let pie_data = calculator.generate_pie_chart_data(&report);

    //     assert_eq!(pie_data.len(), 3);
    //     assert_eq!(pie_data[0], ("Food".to_string(), 50.0));
    //     assert_eq!(pie_data[1], ("Transport".to_string(), 30.0));
    //     assert_eq!(pie_data[2], ("Entertainment".to_string(), 20.0));
    // }

    // #[test]
    // fn test_currency_formatting() {
    //     let calculator = CategoryBreakdownCalculator {
    //         data_source: (), // Mock data source for testing
    //     };

    //     let formatted = calculator.format_currency(dec!(1234.56), "USD");
    //     assert_eq!(formatted, "USD 1234.56");

    //     let formatted_zero = calculator.format_currency(dec!(0.00), "EUR");
    //     assert_eq!(formatted_zero, "EUR 0.00");
    // }
}
