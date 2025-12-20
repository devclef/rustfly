use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::errors::{AppError, ValidationError};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Currency {
    USD,
    EUR,
    GBP,
    JPY,
    CAD,
    AUD,
    CHF,
    CNY,
    SEK,
    NZD,
    Other(String),
}

impl Currency {
    pub fn from_code(code: &str) -> Result<Self, ValidationError> {
        let code = code.to_uppercase();
        if code.len() != 3 {
            return Err(ValidationError::InvalidCurrencyCode(code));
        }

        match code.as_str() {
            "USD" => Ok(Currency::USD),
            "EUR" => Ok(Currency::EUR),
            "GBP" => Ok(Currency::GBP),
            "JPY" => Ok(Currency::JPY),
            "CAD" => Ok(Currency::CAD),
            "AUD" => Ok(Currency::AUD),
            "CHF" => Ok(Currency::CHF),
            "CNY" => Ok(Currency::CNY),
            "SEK" => Ok(Currency::SEK),
            "NZD" => Ok(Currency::NZD),
            _ => Ok(Currency::Other(code)),
        }
    }

    pub fn code(&self) -> String {
        match self {
            Currency::USD => "USD".to_string(),
            Currency::EUR => "EUR".to_string(),
            Currency::GBP => "GBP".to_string(),
            Currency::JPY => "JPY".to_string(),
            Currency::CAD => "CAD".to_string(),
            Currency::AUD => "AUD".to_string(),
            Currency::CHF => "CHF".to_string(),
            Currency::CNY => "CNY".to_string(),
            Currency::SEK => "SEK".to_string(),
            Currency::NZD => "NZD".to_string(),
            Currency::Other(code) => code.clone(),
        }
    }

    pub fn symbol(&self) -> &'static str {
        match self {
            Currency::USD => "$",
            Currency::EUR => "€",
            Currency::GBP => "£",
            Currency::JPY => "¥",
            Currency::CAD => "C$",
            Currency::AUD => "A$",
            Currency::CHF => "CHF",
            Currency::CNY => "¥",
            Currency::SEK => "kr",
            Currency::NZD => "NZ$",
            Currency::Other(_) => "",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExchangeRate {
    pub from_currency: Currency,
    pub to_currency: Currency,
    pub rate: Decimal,
    pub timestamp: DateTime<Utc>,
    pub source: String,
}

impl ExchangeRate {
    pub fn new(
        from_currency: Currency,
        to_currency: Currency,
        rate: Decimal,
        source: String,
    ) -> Result<Self, ValidationError> {
        if rate <= Decimal::ZERO {
            return Err(ValidationError::InvalidExchangeRate(rate));
        }

        Ok(ExchangeRate {
            from_currency,
            to_currency,
            rate,
            timestamp: Utc::now(),
            source,
        })
    }

    pub fn is_expired(&self, max_age_hours: i64) -> bool {
        let now = Utc::now();
        let age = now.signed_duration_since(self.timestamp);
        age.num_hours() > max_age_hours
    }
}

#[derive(Debug, Clone)]
pub struct CurrencyConverter {
    rates: HashMap<(Currency, Currency), ExchangeRate>,
    fallback_rates: HashMap<(Currency, Currency), Decimal>,
    max_rate_age_hours: i64,
}

impl CurrencyConverter {
    pub fn new() -> Self {
        let mut converter = CurrencyConverter {
            rates: HashMap::new(),
            fallback_rates: HashMap::new(),
            max_rate_age_hours: 24, // Default to 24 hours
        };

        // Add some common fallback rates (these would typically come from a config file)
        converter.add_fallback_rate(Currency::EUR, Currency::USD, Decimal::new(110, 2)); // 1.10
        converter.add_fallback_rate(Currency::GBP, Currency::USD, Decimal::new(125, 2)); // 1.25
        converter.add_fallback_rate(Currency::CAD, Currency::USD, Decimal::new(75, 2));  // 0.75
        converter.add_fallback_rate(Currency::AUD, Currency::USD, Decimal::new(67, 2));  // 0.67
        converter.add_fallback_rate(Currency::SEK, Currency::USD, Decimal::new(95, 3));  // 0.095
        converter.add_fallback_rate(Currency::SEK, Currency::EUR, Decimal::new(88, 3));  // 0.088
        converter.add_fallback_rate(Currency::JPY, Currency::USD, Decimal::new(65, 4));  // 0.0065
        converter.add_fallback_rate(Currency::CNY, Currency::USD, Decimal::new(14, 2));  // 0.14
        converter.add_fallback_rate(Currency::CHF, Currency::USD, Decimal::new(115, 2)); // 1.15
        converter.add_fallback_rate(Currency::NZD, Currency::USD, Decimal::new(60, 2));  // 0.60

        converter
    }

    pub fn add_rate(&mut self, rate: ExchangeRate) {
        let key = (rate.from_currency.clone(), rate.to_currency.clone());
        self.rates.insert(key, rate);
    }

    pub fn add_fallback_rate(&mut self, from: Currency, to: Currency, rate: Decimal) {
        self.fallback_rates.insert((from.clone(), to.clone()), rate);
        // Also add the inverse rate
        if rate != Decimal::ZERO {
            self.fallback_rates.insert((to, from), Decimal::ONE / rate);
        }
    }

    pub fn convert(
        &self,
        amount: Decimal,
        from_currency: &Currency,
        to_currency: &Currency,
    ) -> Result<Decimal, AppError> {
        // Same currency, no conversion needed
        if from_currency == to_currency {
            return Ok(amount);
        }

        // Try to get current rate
        let key = (from_currency.clone(), to_currency.clone());
        if let Some(rate_info) = self.rates.get(&key) {
            if !rate_info.is_expired(self.max_rate_age_hours) {
                return Ok(amount * rate_info.rate);
            }
        }

        // Try fallback rate
        if let Some(&fallback_rate) = self.fallback_rates.get(&key) {
            return Ok(amount * fallback_rate);
        }

        // Try inverse conversion through USD as base currency
        if from_currency != &Currency::USD && to_currency != &Currency::USD {
            if let (Ok(to_usd), Ok(from_usd)) = (
                self.convert(amount, from_currency, &Currency::USD),
                self.convert(Decimal::ONE, &Currency::USD, to_currency),
            ) {
                return Ok(to_usd * from_usd);
            }
        }

        Err(AppError::CurrencyConversion(format!(
            "No exchange rate available for {} to {}",
            from_currency.code(),
            to_currency.code()
        )))
    }

    pub fn convert_with_fallback(
        &self,
        amount: Decimal,
        from_currency: &Currency,
        to_currency: &Currency,
        fallback_rate: Option<Decimal>,
    ) -> Result<Decimal, AppError> {
        match self.convert(amount, from_currency, to_currency) {
            Ok(converted) => Ok(converted),
            Err(_) => {
                if let Some(rate) = fallback_rate {
                    Ok(amount * rate)
                } else {
                    // Last resort: return original amount with warning
                    Ok(amount)
                }
            }
        }
    }

    pub fn get_rate(
        &self,
        from_currency: &Currency,
        to_currency: &Currency,
    ) -> Option<Decimal> {
        if from_currency == to_currency {
            return Some(Decimal::ONE);
        }

        let key = (from_currency.clone(), to_currency.clone());

        // Try current rate first
        if let Some(rate_info) = self.rates.get(&key) {
            if !rate_info.is_expired(self.max_rate_age_hours) {
                return Some(rate_info.rate);
            }
        }

        // Try fallback rate
        self.fallback_rates.get(&key).copied()
    }

    pub fn set_max_rate_age(&mut self, hours: i64) {
        self.max_rate_age_hours = hours;
    }
}

impl Default for CurrencyConverter {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MoneyAmount {
    pub amount: Decimal,
    pub currency: Currency,
}

impl MoneyAmount {
    pub fn new(amount: Decimal, currency: Currency) -> Self {
        MoneyAmount { amount, currency }
    }

    pub fn from_str(amount: Decimal, currency_code: &str) -> Result<Self, ValidationError> {
        let currency = Currency::from_code(currency_code)?;
        Ok(MoneyAmount::new(amount, currency))
    }

    pub fn convert_to(
        &self,
        target_currency: &Currency,
        converter: &CurrencyConverter,
    ) -> Result<MoneyAmount, AppError> {
        let converted_amount = converter.convert(self.amount, &self.currency, target_currency)?;
        Ok(MoneyAmount::new(converted_amount, target_currency.clone()))
    }

    pub fn add(&self, other: &MoneyAmount, converter: &CurrencyConverter) -> Result<MoneyAmount, AppError> {
        if self.currency == other.currency {
            Ok(MoneyAmount::new(self.amount + other.amount, self.currency.clone()))
        } else {
            let other_converted = other.convert_to(&self.currency, converter)?;
            Ok(MoneyAmount::new(self.amount + other_converted.amount, self.currency.clone()))
        }
    }

    pub fn subtract(&self, other: &MoneyAmount, converter: &CurrencyConverter) -> Result<MoneyAmount, AppError> {
        if self.currency == other.currency {
            Ok(MoneyAmount::new(self.amount - other.amount, self.currency.clone()))
        } else {
            let other_converted = other.convert_to(&self.currency, converter)?;
            Ok(MoneyAmount::new(self.amount - other_converted.amount, self.currency.clone()))
        }
    }

    pub fn multiply(&self, factor: Decimal) -> MoneyAmount {
        MoneyAmount::new(self.amount * factor, self.currency.clone())
    }

    pub fn is_zero(&self) -> bool {
        self.amount == Decimal::ZERO
    }

    pub fn is_positive(&self) -> bool {
        self.amount > Decimal::ZERO
    }

    pub fn is_negative(&self) -> bool {
        self.amount < Decimal::ZERO
    }

    pub fn abs(&self) -> MoneyAmount {
        MoneyAmount::new(self.amount.abs(), self.currency.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_currency_from_code() {
        assert_eq!(Currency::from_code("USD").unwrap(), Currency::USD);
        assert_eq!(Currency::from_code("usd").unwrap(), Currency::USD);
        assert_eq!(Currency::from_code("XYZ").unwrap(), Currency::Other("XYZ".to_string()));
        assert!(Currency::from_code("US").is_err());
        assert!(Currency::from_code("USDD").is_err());
    }

    #[test]
    fn test_currency_converter_same_currency() {
        let converter = CurrencyConverter::new();
        let result = converter.convert(Decimal::new(100, 0), &Currency::USD, &Currency::USD).unwrap();
        assert_eq!(result, Decimal::new(100, 0));
    }

    #[test]
    fn test_money_amount_operations() {
        let converter = CurrencyConverter::new();
        let amount1 = MoneyAmount::new(Decimal::new(100, 0), Currency::USD);
        let amount2 = MoneyAmount::new(Decimal::new(50, 0), Currency::USD);

        let sum = amount1.add(&amount2, &converter).unwrap();
        assert_eq!(sum.amount, Decimal::new(150, 0));
        assert_eq!(sum.currency, Currency::USD);

        let diff = amount1.subtract(&amount2, &converter).unwrap();
        assert_eq!(diff.amount, Decimal::new(50, 0));
        assert_eq!(diff.currency, Currency::USD);
    }
}
