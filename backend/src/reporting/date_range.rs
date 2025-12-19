use anyhow::Result;
use chrono::{NaiveDate, Duration, Datelike};
use serde::{Deserialize, Serialize};
use shared::{DateRange, Transaction};
use shared::errors::ValidationError;

/// Time period types for generating date series
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TimePeriod {
    Daily,
    Weekly,
    Monthly,
    Quarterly,
    Yearly,
    Custom(i64), // Custom interval in days
}

impl TimePeriod {
    /// Get the number of days for this time period
    pub fn days(&self) -> i64 {
        match self {
            TimePeriod::Daily => 1,
            TimePeriod::Weekly => 7,
            TimePeriod::Monthly => 30, // Approximate
            TimePeriod::Quarterly => 90, // Approximate
            TimePeriod::Yearly => 365, // Approximate
            TimePeriod::Custom(days) => *days,
        }
    }

    /// Check if this time period is valid
    pub fn validate(&self) -> Result<(), ValidationError> {
        match self {
            TimePeriod::Custom(days) => {
                if *days <= 0 {
                    return Err(ValidationError::InvalidDateRange {
                        start: NaiveDate::from_ymd_opt(2000, 1, 1).unwrap(),
                        end: NaiveDate::from_ymd_opt(2000, 1, 1).unwrap(),
                        message: format!("Custom time period must be positive, got {} days", days),
                    });
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}

/// Date range filter with advanced filtering and series generation capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DateRangeFilter {
    /// The date range to filter by
    pub date_range: DateRange,
    /// Time period for generating date series
    pub time_period: TimePeriod,
    /// Whether to include weekends in daily series
    pub include_weekends: bool,
    /// Whether to align dates to period boundaries (e.g., month start for monthly)
    pub align_to_period: bool,
}

impl DateRangeFilter {
    /// Create a new date range filter
    pub fn new(date_range: DateRange, time_period: TimePeriod) -> Result<Self, ValidationError> {
        date_range.validate()?;
        time_period.validate()?;
        
        Ok(Self {
            date_range,
            time_period,
            include_weekends: true,
            align_to_period: false,
        })
    }

    /// Create a daily date range filter
    pub fn daily(start: NaiveDate, end: NaiveDate) -> Result<Self, ValidationError> {
        let date_range = DateRange::new(start, end)?;
        Self::new(date_range, TimePeriod::Daily)
    }

    /// Create a weekly date range filter
    pub fn weekly(start: NaiveDate, end: NaiveDate) -> Result<Self, ValidationError> {
        let date_range = DateRange::new(start, end)?;
        Self::new(date_range, TimePeriod::Weekly)
    }

    /// Create a monthly date range filter
    pub fn monthly(start: NaiveDate, end: NaiveDate) -> Result<Self, ValidationError> {
        let date_range = DateRange::new(start, end)?;
        Self::new(date_range, TimePeriod::Monthly)
    }

    /// Create a yearly date range filter
    pub fn yearly(start: NaiveDate, end: NaiveDate) -> Result<Self, ValidationError> {
        let date_range = DateRange::new(start, end)?;
        Self::new(date_range, TimePeriod::Yearly)
    }

    /// Set whether to include weekends in daily series
    pub fn with_weekends(mut self, include_weekends: bool) -> Self {
        self.include_weekends = include_weekends;
        self
    }

    /// Set whether to align dates to period boundaries
    pub fn with_period_alignment(mut self, align_to_period: bool) -> Self {
        self.align_to_period = align_to_period;
        self
    }

    /// Check if a date falls within the filter range
    pub fn contains_date(&self, date: &NaiveDate) -> bool {
        self.date_range.contains(date)
    }

    /// Filter transactions by date range
    pub fn filter_transactions<'a>(&self, transactions: &'a [Transaction]) -> Vec<&'a Transaction> {
        transactions
            .iter()
            .filter(|transaction| self.contains_date(&transaction.date))
            .collect()
    }

    /// Generate a series of dates based on the time period
    pub fn generate_date_series(&self) -> Result<Vec<NaiveDate>, ValidationError> {
        let mut dates = Vec::new();
        let mut current_date = self.get_aligned_start_date();
        let end_date = self.date_range.end;

        while current_date <= end_date {
            // Skip weekends if requested for daily periods
            if self.time_period == TimePeriod::Daily && !self.include_weekends {
                let weekday = current_date.weekday();
                if weekday == chrono::Weekday::Sat || weekday == chrono::Weekday::Sun {
                    current_date = current_date + Duration::days(1);
                    continue;
                }
            }

            dates.push(current_date);
            current_date = self.get_next_date(current_date)?;
        }

        Ok(dates)
    }

    /// Get the aligned start date based on period alignment settings
    fn get_aligned_start_date(&self) -> NaiveDate {
        if !self.align_to_period {
            return self.date_range.start;
        }

        match self.time_period {
            TimePeriod::Monthly => {
                // Align to first day of month
                NaiveDate::from_ymd_opt(
                    self.date_range.start.year(),
                    self.date_range.start.month(),
                    1,
                ).unwrap_or(self.date_range.start)
            }
            TimePeriod::Quarterly => {
                // Align to first day of quarter
                let quarter_month = match self.date_range.start.month() {
                    1..=3 => 1,
                    4..=6 => 4,
                    7..=9 => 7,
                    10..=12 => 10,
                    _ => 1,
                };
                NaiveDate::from_ymd_opt(
                    self.date_range.start.year(),
                    quarter_month,
                    1,
                ).unwrap_or(self.date_range.start)
            }
            TimePeriod::Yearly => {
                // Align to first day of year
                NaiveDate::from_ymd_opt(
                    self.date_range.start.year(),
                    1,
                    1,
                ).unwrap_or(self.date_range.start)
            }
            TimePeriod::Weekly => {
                // Align to Monday of the week
                let days_since_monday = self.date_range.start.weekday().num_days_from_monday();
                self.date_range.start - Duration::days(days_since_monday as i64)
            }
            _ => self.date_range.start,
        }
    }

    /// Get the next date in the series based on the time period
    fn get_next_date(&self, current_date: NaiveDate) -> Result<NaiveDate, ValidationError> {
        match self.time_period {
            TimePeriod::Daily => Ok(current_date + Duration::days(1)),
            TimePeriod::Weekly => Ok(current_date + Duration::weeks(1)),
            TimePeriod::Monthly => {
                // Add one month, handling month boundaries correctly
                if current_date.month() == 12 {
                    NaiveDate::from_ymd_opt(current_date.year() + 1, 1, current_date.day())
                        .or_else(|| NaiveDate::from_ymd_opt(current_date.year() + 1, 1, 28))
                        .ok_or_else(|| ValidationError::InvalidDateRange {
                            start: current_date,
                            end: current_date,
                            message: "Failed to calculate next month".to_string(),
                        })
                } else {
                    NaiveDate::from_ymd_opt(current_date.year(), current_date.month() + 1, current_date.day())
                        .or_else(|| NaiveDate::from_ymd_opt(current_date.year(), current_date.month() + 1, 28))
                        .ok_or_else(|| ValidationError::InvalidDateRange {
                            start: current_date,
                            end: current_date,
                            message: "Failed to calculate next month".to_string(),
                        })
                }
            }
            TimePeriod::Quarterly => {
                // Add three months
                let mut next_date = current_date;
                for _ in 0..3 {
                    next_date = self.get_next_date_monthly(next_date)?;
                }
                Ok(next_date)
            }
            TimePeriod::Yearly => {
                NaiveDate::from_ymd_opt(current_date.year() + 1, current_date.month(), current_date.day())
                    .or_else(|| NaiveDate::from_ymd_opt(current_date.year() + 1, current_date.month(), 28))
                    .ok_or_else(|| ValidationError::InvalidDateRange {
                        start: current_date,
                        end: current_date,
                        message: "Failed to calculate next year".to_string(),
                    })
            }
            TimePeriod::Custom(days) => Ok(current_date + Duration::days(days)),
        }
    }

    /// Helper method for monthly date calculation
    fn get_next_date_monthly(&self, current_date: NaiveDate) -> Result<NaiveDate, ValidationError> {
        if current_date.month() == 12 {
            NaiveDate::from_ymd_opt(current_date.year() + 1, 1, current_date.day())
                .or_else(|| NaiveDate::from_ymd_opt(current_date.year() + 1, 1, 28))
                .ok_or_else(|| ValidationError::InvalidDateRange {
                    start: current_date,
                    end: current_date,
                    message: "Failed to calculate next month".to_string(),
                })
        } else {
            NaiveDate::from_ymd_opt(current_date.year(), current_date.month() + 1, current_date.day())
                .or_else(|| NaiveDate::from_ymd_opt(current_date.year(), current_date.month() + 1, 28))
                .ok_or_else(|| ValidationError::InvalidDateRange {
                    start: current_date,
                    end: current_date,
                    message: "Failed to calculate next month".to_string(),
                })
        }
    }

    /// Get the total number of periods in the date range
    pub fn period_count(&self) -> i64 {
        let duration_days = self.date_range.duration_days();
        let period_days = self.time_period.days();
        
        if period_days == 0 {
            return 0;
        }
        
        (duration_days + period_days - 1) / period_days // Ceiling division
    }

    /// Create a date range filter for the last N days
    pub fn last_days(days: i64, time_period: TimePeriod) -> Result<Self, ValidationError> {
        let end_date = chrono::Utc::now().naive_utc().date();
        let start_date = end_date - Duration::days(days);
        let date_range = DateRange::new(start_date, end_date)?;
        Self::new(date_range, time_period)
    }

    /// Create a date range filter for the last N months
    pub fn last_months(months: i32, time_period: TimePeriod) -> Result<Self, ValidationError> {
        let end_date = chrono::Utc::now().naive_utc().date();
        let start_date = if end_date.month() as i32 > months {
            NaiveDate::from_ymd_opt(end_date.year(), (end_date.month() as i32 - months) as u32, end_date.day())
                .unwrap_or_else(|| end_date - Duration::days(months as i64 * 30))
        } else {
            let year_diff = (months - end_date.month() as i32 + 11) / 12;
            let new_month = 12 - ((months - end_date.month() as i32 - 1) % 12);
            NaiveDate::from_ymd_opt(end_date.year() - year_diff, new_month as u32, end_date.day())
                .unwrap_or_else(|| end_date - Duration::days(months as i64 * 30))
        };
        
        let date_range = DateRange::new(start_date, end_date)?;
        Self::new(date_range, time_period)
    }

    /// Create a date range filter for the current year
    pub fn current_year(time_period: TimePeriod) -> Result<Self, ValidationError> {
        let now = chrono::Utc::now().naive_utc().date();
        let start_date = NaiveDate::from_ymd_opt(now.year(), 1, 1).unwrap();
        let end_date = NaiveDate::from_ymd_opt(now.year(), 12, 31).unwrap();
        let date_range = DateRange::new(start_date, end_date)?;
        Self::new(date_range, time_period)
    }

    /// Validate the date range filter
    pub fn validate(&self) -> Result<(), ValidationError> {
        self.date_range.validate()?;
        self.time_period.validate()?;
        Ok(())
    }

    /// Get a summary of the date range filter
    pub fn summary(&self) -> DateRangeFilterSummary {
        DateRangeFilterSummary {
            start_date: self.date_range.start,
            end_date: self.date_range.end,
            duration_days: self.date_range.duration_days(),
            time_period: self.time_period.clone(),
            estimated_points: self.period_count(),
            include_weekends: self.include_weekends,
            align_to_period: self.align_to_period,
        }
    }
}

/// Summary information about a date range filter
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DateRangeFilterSummary {
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub duration_days: i64,
    pub time_period: TimePeriod,
    pub estimated_points: i64,
    pub include_weekends: bool,
    pub align_to_period: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn test_time_period_days() {
        assert_eq!(TimePeriod::Daily.days(), 1);
        assert_eq!(TimePeriod::Weekly.days(), 7);
        assert_eq!(TimePeriod::Monthly.days(), 30);
        assert_eq!(TimePeriod::Custom(14).days(), 14);
    }

    #[test]
    fn test_time_period_validation() {
        assert!(TimePeriod::Daily.validate().is_ok());
        assert!(TimePeriod::Custom(1).validate().is_ok());
        assert!(TimePeriod::Custom(0).validate().is_err());
        assert!(TimePeriod::Custom(-1).validate().is_err());
    }

    #[test]
    fn test_date_range_filter_creation() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
        
        let filter = DateRangeFilter::daily(start, end).unwrap();
        assert_eq!(filter.date_range.start, start);
        assert_eq!(filter.date_range.end, end);
        assert_eq!(filter.time_period, TimePeriod::Daily);
    }

    #[test]
    fn test_contains_date() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
        let filter = DateRangeFilter::daily(start, end).unwrap();
        
        assert!(filter.contains_date(&NaiveDate::from_ymd_opt(2024, 1, 15).unwrap()));
        assert!(filter.contains_date(&start));
        assert!(filter.contains_date(&end));
        assert!(!filter.contains_date(&NaiveDate::from_ymd_opt(2023, 12, 31).unwrap()));
        assert!(!filter.contains_date(&NaiveDate::from_ymd_opt(2024, 2, 1).unwrap()));
    }

    #[test]
    fn test_generate_daily_date_series() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 5).unwrap();
        let filter = DateRangeFilter::daily(start, end).unwrap();
        
        let dates = filter.generate_date_series().unwrap();
        assert_eq!(dates.len(), 5);
        assert_eq!(dates[0], start);
        assert_eq!(dates[4], end);
    }

    #[test]
    fn test_generate_weekly_date_series() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 29).unwrap();
        let filter = DateRangeFilter::weekly(start, end).unwrap();
        
        let dates = filter.generate_date_series().unwrap();
        assert_eq!(dates.len(), 5); // 4 weeks + 1 day
        assert_eq!(dates[0], start);
        assert_eq!(dates[1], start + Duration::weeks(1));
    }

    #[test]
    fn test_generate_monthly_date_series() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 3, 31).unwrap();
        let filter = DateRangeFilter::monthly(start, end).unwrap();
        
        let dates = filter.generate_date_series().unwrap();
        assert_eq!(dates.len(), 3);
        assert_eq!(dates[0], start);
        assert_eq!(dates[1], NaiveDate::from_ymd_opt(2024, 2, 1).unwrap());
        assert_eq!(dates[2], NaiveDate::from_ymd_opt(2024, 3, 1).unwrap());
    }

    #[test]
    fn test_daily_without_weekends() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap(); // Monday
        let end = NaiveDate::from_ymd_opt(2024, 1, 7).unwrap(); // Sunday
        let filter = DateRangeFilter::daily(start, end).unwrap().with_weekends(false);
        
        let dates = filter.generate_date_series().unwrap();
        // Should exclude Saturday (6th) and Sunday (7th)
        assert_eq!(dates.len(), 5);
        assert!(!dates.contains(&NaiveDate::from_ymd_opt(2024, 1, 6).unwrap()));
        assert!(!dates.contains(&NaiveDate::from_ymd_opt(2024, 1, 7).unwrap()));
    }

    #[test]
    fn test_period_alignment() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 15).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 3, 15).unwrap();
        let filter = DateRangeFilter::monthly(start, end).unwrap().with_period_alignment(true);
        
        let dates = filter.generate_date_series().unwrap();
        // Should start from January 1st due to alignment
        assert_eq!(dates[0], NaiveDate::from_ymd_opt(2024, 1, 1).unwrap());
    }

    #[test]
    fn test_period_count() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 10).unwrap();
        let filter = DateRangeFilter::daily(start, end).unwrap();
        
        assert_eq!(filter.period_count(), 9); // Jan 1 to Jan 10 is 9 days difference
    }

    #[test]
    fn test_last_days() {
        let filter = DateRangeFilter::last_days(30, TimePeriod::Daily).unwrap();
        assert_eq!(filter.date_range.duration_days(), 30);
    }

    #[test]
    fn test_current_year() {
        let filter = DateRangeFilter::current_year(TimePeriod::Monthly).unwrap();
        let now = chrono::Utc::now().naive_utc().date();
        assert_eq!(filter.date_range.start.year(), now.year());
        assert_eq!(filter.date_range.end.year(), now.year());
        assert_eq!(filter.date_range.start.month(), 1);
        assert_eq!(filter.date_range.end.month(), 12);
    }

    #[test]
    fn test_filter_transactions() {
        use shared::Transaction;
        use rust_decimal::Decimal;
        
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
        let filter = DateRangeFilter::daily(start, end).unwrap();
        
        let transactions = vec![
            Transaction::new(
                1,
                NaiveDate::from_ymd_opt(2023, 12, 31).unwrap(),
                Decimal::new(100, 0),
                "USD".to_string(),
                Some(1),
                Some(2),
                None,
                "Before range".to_string(),
            ).unwrap(),
            Transaction::new(
                2,
                NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(),
                Decimal::new(200, 0),
                "USD".to_string(),
                Some(1),
                Some(2),
                None,
                "In range".to_string(),
            ).unwrap(),
            Transaction::new(
                3,
                NaiveDate::from_ymd_opt(2024, 2, 1).unwrap(),
                Decimal::new(300, 0),
                "USD".to_string(),
                Some(1),
                Some(2),
                None,
                "After range".to_string(),
            ).unwrap(),
        ];
        
        let filtered = filter.filter_transactions(&transactions);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].id, 2);
    }

    #[test]
    fn test_summary() {
        let start = NaiveDate::from_ymd_opt(2024, 1, 1).unwrap();
        let end = NaiveDate::from_ymd_opt(2024, 1, 31).unwrap();
        let filter = DateRangeFilter::daily(start, end).unwrap();
        
        let summary = filter.summary();
        assert_eq!(summary.start_date, start);
        assert_eq!(summary.end_date, end);
        assert_eq!(summary.duration_days, 30);
        assert_eq!(summary.time_period, TimePeriod::Daily);
        assert_eq!(summary.estimated_points, 30); // period_count() for 30 days with daily periods
    }
}