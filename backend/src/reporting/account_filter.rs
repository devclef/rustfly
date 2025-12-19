use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use shared::{Account, AccountType};
use shared::errors::{AppError, ValidationError};

/// Represents the selection state of accounts for reporting
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AccountSelection {
    /// Set of selected account IDs
    pub selected_account_ids: HashSet<i64>,
    /// Whether to include all accounts by default
    pub include_all_by_default: bool,
    /// Account type filters - if empty, all types are included
    pub account_type_filters: HashSet<AccountType>,
    /// Whether to only include accounts that contribute to net worth
    pub net_worth_only: bool,
}

impl AccountSelection {
    /// Create a new account selection with all accounts selected by default
    pub fn new() -> Self {
        Self {
            selected_account_ids: HashSet::new(),
            include_all_by_default: true,
            account_type_filters: HashSet::new(),
            net_worth_only: false,
        }
    }

    /// Create a new account selection with specific accounts selected
    pub fn with_accounts(account_ids: &[i64]) -> Self {
        Self {
            selected_account_ids: account_ids.iter().copied().collect(),
            include_all_by_default: false,
            account_type_filters: HashSet::new(),
            net_worth_only: false,
        }
    }

    /// Create a new account selection with account type filtering
    pub fn with_account_types(account_types: &[AccountType]) -> Self {
        Self {
            selected_account_ids: HashSet::new(),
            include_all_by_default: true,
            account_type_filters: account_types.iter().cloned().collect(),
            net_worth_only: false,
        }
    }

    /// Select specific accounts
    pub fn select_accounts(&mut self, account_ids: &[i64]) {
        self.selected_account_ids.extend(account_ids.iter().copied());
        self.include_all_by_default = false;
    }

    /// Deselect specific accounts
    pub fn deselect_accounts(&mut self, account_ids: &[i64]) {
        for &id in account_ids {
            self.selected_account_ids.remove(&id);
        }
    }

    /// Clear all selections
    pub fn clear_selection(&mut self) {
        self.selected_account_ids.clear();
        self.include_all_by_default = false;
    }

    /// Select all accounts
    pub fn select_all(&mut self) {
        self.selected_account_ids.clear();
        self.include_all_by_default = true;
    }

    /// Set account type filters
    pub fn set_account_type_filters(&mut self, account_types: &[AccountType]) {
        self.account_type_filters = account_types.iter().cloned().collect();
    }

    /// Add account type filter
    pub fn add_account_type_filter(&mut self, account_type: AccountType) {
        self.account_type_filters.insert(account_type);
    }

    /// Remove account type filter
    pub fn remove_account_type_filter(&mut self, account_type: &AccountType) {
        self.account_type_filters.remove(account_type);
    }

    /// Clear account type filters
    pub fn clear_account_type_filters(&mut self) {
        self.account_type_filters.clear();
    }

    /// Set whether to only include net worth accounts
    pub fn set_net_worth_only(&mut self, net_worth_only: bool) {
        self.net_worth_only = net_worth_only;
    }

    /// Check if an account is selected based on the current selection criteria
    pub fn is_account_selected(&self, account: &Account) -> bool {
        // Check account type filter first
        if !self.account_type_filters.is_empty() && !self.account_type_filters.contains(&account.account_type) {
            return false;
        }

        // Check net worth filter
        if self.net_worth_only && (!account.include_net_worth || !account.is_asset_or_liability()) {
            return false;
        }

        // Check specific account selection
        if self.include_all_by_default {
            true
        } else {
            self.selected_account_ids.contains(&account.id)
        }
    }

    /// Get the count of selected account IDs (only meaningful when not using include_all_by_default)
    pub fn selected_count(&self) -> usize {
        if self.include_all_by_default {
            0 // Indicates all accounts are selected
        } else {
            self.selected_account_ids.len()
        }
    }

    /// Check if any accounts are selected
    pub fn has_selection(&self) -> bool {
        self.include_all_by_default || !self.selected_account_ids.is_empty()
    }

    /// Validate the account selection
    pub fn validate(&self) -> Result<(), ValidationError> {
        if !self.include_all_by_default && self.selected_account_ids.is_empty() {
            return Err(ValidationError::NoAccountsSelected);
        }

        // Validate that all account IDs are positive
        for &account_id in &self.selected_account_ids {
            if account_id <= 0 {
                return Err(ValidationError::InvalidAccountId(account_id));
            }
        }

        Ok(())
    }
}

impl Default for AccountSelection {
    fn default() -> Self {
        Self::new()
    }
}

/// Account filter with persistence and grouping capabilities
#[derive(Debug, Clone)]
pub struct AccountFilter {
    selection: AccountSelection,
    account_groups: HashMap<String, Vec<i64>>,
}

impl AccountFilter {
    /// Create a new account filter
    pub fn new() -> Self {
        Self {
            selection: AccountSelection::new(),
            account_groups: HashMap::new(),
        }
    }

    /// Create a new account filter with specific selection
    pub fn with_selection(selection: AccountSelection) -> Result<Self, ValidationError> {
        selection.validate()?;
        Ok(Self {
            selection,
            account_groups: HashMap::new(),
        })
    }

    /// Get the current account selection
    pub fn selection(&self) -> &AccountSelection {
        &self.selection
    }

    /// Get a mutable reference to the account selection
    pub fn selection_mut(&mut self) -> &mut AccountSelection {
        &mut self.selection
    }

    /// Set the account selection
    pub fn set_selection(&mut self, selection: AccountSelection) -> Result<(), ValidationError> {
        selection.validate()?;
        self.selection = selection;
        Ok(())
    }

    /// Select specific accounts
    pub fn select_accounts(&mut self, account_ids: &[i64]) {
        self.selection.select_accounts(account_ids);
    }

    /// Deselect specific accounts
    pub fn deselect_accounts(&mut self, account_ids: &[i64]) {
        self.selection.deselect_accounts(account_ids);
    }

    /// Filter a list of accounts based on the current selection
    pub fn filter_accounts<'a>(&self, accounts: &'a [Account]) -> Vec<&'a Account> {
        accounts
            .iter()
            .filter(|account| self.selection.is_account_selected(account))
            .collect()
    }

    /// Group accounts by type
    pub fn group_accounts_by_type<'a>(&self, accounts: &'a [Account]) -> HashMap<AccountType, Vec<&'a Account>> {
        let filtered_accounts = self.filter_accounts(accounts);
        let mut groups = HashMap::new();

        for account in filtered_accounts {
            groups
                .entry(account.account_type.clone())
                .or_insert_with(Vec::new)
                .push(account);
        }

        groups
    }

    /// Create a named group of accounts
    pub fn create_account_group(&mut self, group_name: String, account_ids: Vec<i64>) -> Result<(), ValidationError> {
        // Validate account IDs
        for &account_id in &account_ids {
            if account_id <= 0 {
                return Err(ValidationError::InvalidAccountId(account_id));
            }
        }

        if group_name.trim().is_empty() {
            return Err(ValidationError::EmptyAccountName);
        }

        self.account_groups.insert(group_name, account_ids);
        Ok(())
    }

    /// Get accounts in a named group
    pub fn get_account_group(&self, group_name: &str) -> Option<&Vec<i64>> {
        self.account_groups.get(group_name)
    }

    /// Remove a named group
    pub fn remove_account_group(&mut self, group_name: &str) -> Option<Vec<i64>> {
        self.account_groups.remove(group_name)
    }

    /// List all group names
    pub fn list_group_names(&self) -> Vec<&String> {
        self.account_groups.keys().collect()
    }

    /// Select accounts from a named group
    pub fn select_account_group(&mut self, group_name: &str) -> Result<(), AppError> {
        if let Some(account_ids) = self.account_groups.get(group_name) {
            self.selection.select_accounts(account_ids);
            Ok(())
        } else {
            Err(AppError::NotFound(format!("Account group '{}' not found", group_name)))
        }
    }

    /// Get statistics about the current selection
    pub fn get_selection_stats(&self, accounts: &[Account]) -> SelectionStats {
        let filtered_accounts = self.filter_accounts(accounts);
        let mut stats = SelectionStats::new();

        for account in &filtered_accounts {
            stats.total_accounts += 1;
            match account.account_type {
                AccountType::Asset => stats.asset_accounts += 1,
                AccountType::Liability => stats.liability_accounts += 1,
                AccountType::Revenue => stats.revenue_accounts += 1,
                AccountType::Expense => stats.expense_accounts += 1,
                AccountType::Initial => stats.initial_accounts += 1,
            }

            if account.include_net_worth {
                stats.net_worth_accounts += 1;
            }
        }

        stats.total_available = accounts.len();
        stats
    }

    /// Validate the current filter configuration
    pub fn validate(&self) -> Result<(), ValidationError> {
        self.selection.validate()
    }

    /// Serialize the filter to JSON for persistence
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        #[derive(Serialize)]
        struct SerializableFilter {
            selection: AccountSelection,
            account_groups: HashMap<String, Vec<i64>>,
        }

        let serializable = SerializableFilter {
            selection: self.selection.clone(),
            account_groups: self.account_groups.clone(),
        };

        serde_json::to_string(&serializable)
    }

    /// Deserialize the filter from JSON
    pub fn from_json(json: &str) -> Result<Self, Box<dyn std::error::Error>> {
        #[derive(Deserialize)]
        struct SerializableFilter {
            selection: AccountSelection,
            account_groups: HashMap<String, Vec<i64>>,
        }

        let serializable: SerializableFilter = serde_json::from_str(json)?;
        serializable.selection.validate()?;

        Ok(Self {
            selection: serializable.selection,
            account_groups: serializable.account_groups,
        })
    }
}

impl Default for AccountFilter {
    fn default() -> Self {
        Self::new()
    }
}

/// Statistics about account selection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectionStats {
    pub total_available: usize,
    pub total_accounts: usize,
    pub asset_accounts: usize,
    pub liability_accounts: usize,
    pub revenue_accounts: usize,
    pub expense_accounts: usize,
    pub initial_accounts: usize,
    pub net_worth_accounts: usize,
}

impl SelectionStats {
    fn new() -> Self {
        Self {
            total_available: 0,
            total_accounts: 0,
            asset_accounts: 0,
            liability_accounts: 0,
            revenue_accounts: 0,
            expense_accounts: 0,
            initial_accounts: 0,
            net_worth_accounts: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_accounts() -> Vec<Account> {
        vec![
            Account::new(1, "Checking".to_string(), AccountType::Asset, "USD".to_string(), 
                       rust_decimal::Decimal::new(1000, 0), true).unwrap(),
            Account::new(2, "Savings".to_string(), AccountType::Asset, "USD".to_string(), 
                       rust_decimal::Decimal::new(5000, 0), true).unwrap(),
            Account::new(3, "Credit Card".to_string(), AccountType::Liability, "USD".to_string(), 
                       rust_decimal::Decimal::new(500, 0), true).unwrap(),
            Account::new(4, "Groceries".to_string(), AccountType::Expense, "USD".to_string(), 
                       rust_decimal::Decimal::ZERO, false).unwrap(),
        ]
    }

    #[test]
    fn test_account_selection_default() {
        let selection = AccountSelection::new();
        assert!(selection.include_all_by_default);
        assert!(selection.selected_account_ids.is_empty());
        assert!(selection.account_type_filters.is_empty());
        assert!(!selection.net_worth_only);
    }

    #[test]
    fn test_account_selection_with_accounts() {
        let selection = AccountSelection::with_accounts(&[1, 2, 3]);
        assert!(!selection.include_all_by_default);
        assert_eq!(selection.selected_account_ids.len(), 3);
        assert!(selection.selected_account_ids.contains(&1));
        assert!(selection.selected_account_ids.contains(&2));
        assert!(selection.selected_account_ids.contains(&3));
    }

    #[test]
    fn test_account_filter_basic() {
        let accounts = create_test_accounts();
        let filter = AccountFilter::new();
        
        let filtered = filter.filter_accounts(&accounts);
        assert_eq!(filtered.len(), 4); // All accounts selected by default
    }

    #[test]
    fn test_account_filter_with_selection() {
        let accounts = create_test_accounts();
        let mut filter = AccountFilter::new();
        filter.select_accounts(&[1, 2]);
        
        let filtered = filter.filter_accounts(&accounts);
        assert_eq!(filtered.len(), 2);
        assert_eq!(filtered[0].id, 1);
        assert_eq!(filtered[1].id, 2);
    }

    #[test]
    fn test_account_filter_by_type() {
        let accounts = create_test_accounts();
        let mut selection = AccountSelection::new();
        selection.set_account_type_filters(&[AccountType::Asset]);
        
        let filter = AccountFilter::with_selection(selection).unwrap();
        let filtered = filter.filter_accounts(&accounts);
        
        assert_eq!(filtered.len(), 2); // Only asset accounts
        assert!(filtered.iter().all(|a| a.account_type == AccountType::Asset));
    }

    #[test]
    fn test_account_filter_net_worth_only() {
        let accounts = create_test_accounts();
        let mut selection = AccountSelection::new();
        selection.set_net_worth_only(true);
        
        let filter = AccountFilter::with_selection(selection).unwrap();
        let filtered = filter.filter_accounts(&accounts);
        
        assert_eq!(filtered.len(), 3); // Checking, Savings, Credit Card (not Groceries)
        assert!(filtered.iter().all(|a| a.include_net_worth && a.is_asset_or_liability()));
    }

    #[test]
    fn test_account_groups() {
        let mut filter = AccountFilter::new();
        
        filter.create_account_group("Main Accounts".to_string(), vec![1, 2]).unwrap();
        filter.create_account_group("Credit Accounts".to_string(), vec![3]).unwrap();
        
        assert_eq!(filter.list_group_names().len(), 2);
        assert_eq!(filter.get_account_group("Main Accounts"), Some(&vec![1, 2]));
        assert_eq!(filter.get_account_group("Credit Accounts"), Some(&vec![3]));
    }

    #[test]
    fn test_selection_stats() {
        let accounts = create_test_accounts();
        let filter = AccountFilter::new();
        
        let stats = filter.get_selection_stats(&accounts);
        assert_eq!(stats.total_available, 4);
        assert_eq!(stats.total_accounts, 4);
        assert_eq!(stats.asset_accounts, 2);
        assert_eq!(stats.liability_accounts, 1);
        assert_eq!(stats.expense_accounts, 1);
        assert_eq!(stats.net_worth_accounts, 3);
    }

    #[test]
    fn test_filter_serialization() {
        let mut filter = AccountFilter::new();
        filter.select_accounts(&[1, 2, 3]);
        filter.create_account_group("Test Group".to_string(), vec![1, 2]).unwrap();
        
        let json = filter.to_json().unwrap();
        let deserialized = AccountFilter::from_json(&json).unwrap();
        
        assert_eq!(deserialized.selection.selected_account_ids, filter.selection.selected_account_ids);
        assert_eq!(deserialized.account_groups, filter.account_groups);
    }

    #[test]
    fn test_validation_errors() {
        let mut selection = AccountSelection::new();
        selection.clear_selection(); // No accounts selected and not include_all_by_default
        
        assert!(selection.validate().is_err());
        
        selection.select_accounts(&[-1]); // Invalid account ID
        assert!(selection.validate().is_err());
    }
}