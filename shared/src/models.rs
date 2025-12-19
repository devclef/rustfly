use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::errors::ValidationError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AccountType {
    Asset,
    Expense,
    Revenue,
    Liability,
    Initial,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: i64,
    pub name: String,
    pub account_type: AccountType,
    pub currency_code: String,
    pub current_balance: Decimal,
    pub include_net_worth: bool,
}

impl Account {
    pub fn new(
        id: i64,
        name: String,
        account_type: AccountType,
        currency_code: String,
        current_balance: Decimal,
        include_net_worth: bool,
    ) -> Result<Self, ValidationError> {
        let account = Account {
            id,
            name,
            account_type,
            currency_code,
            current_balance,
            include_net_worth,
        };
        account.validate()?;
        Ok(account)
    }

    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.id <= 0 {
            return Err(ValidationError::InvalidAccountId(self.id));
        }

        if self.name.trim().is_empty() {
            return Err(ValidationError::EmptyAccountName);
        }

        if self.currency_code.len() != 3 {
            return Err(ValidationError::InvalidCurrencyCode(self.currency_code.clone()));
        }

        // Ensure currency code is uppercase
        if self.currency_code != self.currency_code.to_uppercase() {
            return Err(ValidationError::InvalidCurrencyCode(self.currency_code.clone()));
        }

        Ok(())
    }

    pub fn is_asset_or_liability(&self) -> bool {
        matches!(self.account_type, AccountType::Asset | AccountType::Liability)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: i64,
    pub date: NaiveDate,
    pub amount: Decimal,
    pub currency_code: String,
    pub source_account_id: Option<i64>,
    pub destination_account_id: Option<i64>,
    pub category: Option<String>,
    pub description: String,
}

impl Transaction {
    pub fn new(
        id: i64,
        date: NaiveDate,
        amount: Decimal,
        currency_code: String,
        source_account_id: Option<i64>,
        destination_account_id: Option<i64>,
        category: Option<String>,
        description: String,
    ) -> Result<Self, ValidationError> {
        let transaction = Transaction {
            id,
            date,
            amount,
            currency_code,
            source_account_id,
            destination_account_id,
            category,
            description,
        };
        transaction.validate()?;
        Ok(transaction)
    }

    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.id <= 0 {
            return Err(ValidationError::InvalidTransactionId(self.id));
        }

        if self.amount == Decimal::ZERO {
            return Err(ValidationError::ZeroTransactionAmount);
        }

        if self.currency_code.len() != 3 {
            return Err(ValidationError::InvalidCurrencyCode(self.currency_code.clone()));
        }

        if self.currency_code != self.currency_code.to_uppercase() {
            return Err(ValidationError::InvalidCurrencyCode(self.currency_code.clone()));
        }

        if self.source_account_id.is_none() && self.destination_account_id.is_none() {
            return Err(ValidationError::MissingAccountIds);
        }

        if let Some(source_id) = self.source_account_id {
            if source_id <= 0 {
                return Err(ValidationError::InvalidAccountId(source_id));
            }
        }

        if let Some(dest_id) = self.destination_account_id {
            if dest_id <= 0 {
                return Err(ValidationError::InvalidAccountId(dest_id));
            }
        }

        if self.description.trim().is_empty() {
            return Err(ValidationError::EmptyTransactionDescription);
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetWorthPoint {
    pub date: NaiveDate,
    pub value: Decimal,
    pub currency_code: String,
    pub account_breakdown: HashMap<i64, Decimal>,
}

impl NetWorthPoint {
    pub fn new(
        date: NaiveDate,
        value: Decimal,
        currency_code: String,
        account_breakdown: HashMap<i64, Decimal>,
    ) -> Result<Self, ValidationError> {
        let point = NetWorthPoint {
            date,
            value,
            currency_code,
            account_breakdown,
        };
        point.validate()?;
        Ok(point)
    }

    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.currency_code.len() != 3 {
            return Err(ValidationError::InvalidCurrencyCode(self.currency_code.clone()));
        }

        if self.currency_code != self.currency_code.to_uppercase() {
            return Err(ValidationError::InvalidCurrencyCode(self.currency_code.clone()));
        }

        // Validate that all account IDs in breakdown are positive
        for &account_id in self.account_breakdown.keys() {
            if account_id <= 0 {
                return Err(ValidationError::InvalidAccountId(account_id));
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReportType {
    NetWorth,
    IncomeExpenses,
    CategoryBreakdown,
    BalanceHistory,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DateRange {
    pub start: NaiveDate,
    pub end: NaiveDate,
}

impl DateRange {
    pub fn new(start: NaiveDate, end: NaiveDate) -> Result<Self, ValidationError> {
        if start > end {
            return Err(ValidationError::InvalidDateRange {
                start,
                end,
                message: "Start date must be before or equal to end date".to_string(),
            });
        }
        Ok(DateRange { start, end })
    }

    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.start > self.end {
            return Err(ValidationError::InvalidDateRange {
                start: self.start,
                end: self.end,
                message: "Start date must be before or equal to end date".to_string(),
            });
        }
        Ok(())
    }

    pub fn contains(&self, date: &NaiveDate) -> bool {
        date >= &self.start && date <= &self.end
    }

    pub fn duration_days(&self) -> i64 {
        (self.end - self.start).num_days()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportConfig {
    pub selected_accounts: Vec<i64>,
    pub date_range: DateRange,
    pub base_currency: String,
    pub report_type: ReportType,
}

impl ReportConfig {
    pub fn new(
        selected_accounts: Vec<i64>,
        date_range: DateRange,
        base_currency: String,
        report_type: ReportType,
    ) -> Result<Self, ValidationError> {
        let config = ReportConfig {
            selected_accounts,
            date_range,
            base_currency,
            report_type,
        };
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<(), ValidationError> {
        if self.selected_accounts.is_empty() {
            return Err(ValidationError::NoAccountsSelected);
        }

        for &account_id in &self.selected_accounts {
            if account_id <= 0 {
                return Err(ValidationError::InvalidAccountId(account_id));
            }
        }

        if self.base_currency.len() != 3 {
            return Err(ValidationError::InvalidCurrencyCode(self.base_currency.clone()));
        }

        if self.base_currency != self.base_currency.to_uppercase() {
            return Err(ValidationError::InvalidCurrencyCode(self.base_currency.clone()));
        }

        self.date_range.validate()?;

        Ok(())
    }
}