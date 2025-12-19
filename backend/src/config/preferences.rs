use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use anyhow::{anyhow, Result};
use std::path::{Path, PathBuf};
use tokio::fs;
use tracing::{debug, info};
use chrono::{DateTime, Utc};

/// User preferences structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPreferences {
    /// Selected account IDs for reports
    pub selected_accounts: Vec<i64>,
    /// User interface preferences
    pub ui_preferences: UiPreferences,
    /// Report preferences
    pub report_preferences: ReportPreferences,
    /// Last updated timestamp
    pub last_updated: DateTime<Utc>,
    /// Version for migration purposes
    pub version: u32,
}

/// User interface preferences
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiPreferences {
    /// Theme preference (light, dark, auto)
    pub theme: String,
    /// Default currency for display
    pub default_currency: String,
    /// Date format preference
    pub date_format: String,
    /// Number format preference
    pub number_format: String,
    /// Chart preferences
    pub chart_preferences: ChartPreferences,
}

/// Chart display preferences
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChartPreferences {
    /// Default chart type for net worth
    pub default_chart_type: String,
    /// Show data points on line charts
    pub show_data_points: bool,
    /// Show grid lines
    pub show_grid: bool,
    /// Animation enabled
    pub animations_enabled: bool,
    /// Color scheme
    pub color_scheme: String,
}

/// Report generation preferences
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportPreferences {
    /// Default date range for reports (days)
    pub default_date_range_days: u32,
    /// Default report refresh interval (seconds)
    pub auto_refresh_interval: Option<u32>,
    /// Include inactive accounts by default
    pub include_inactive_accounts: bool,
    /// Default export format
    pub default_export_format: String,
    /// Cached report settings by report type
    pub report_settings: HashMap<String, serde_json::Value>,
}

impl Default for UserPreferences {
    fn default() -> Self {
        Self {
            selected_accounts: Vec::new(),
            ui_preferences: UiPreferences::default(),
            report_preferences: ReportPreferences::default(),
            last_updated: Utc::now(),
            version: 1,
        }
    }
}

impl Default for UiPreferences {
    fn default() -> Self {
        Self {
            theme: "auto".to_string(),
            default_currency: "USD".to_string(),
            date_format: "YYYY-MM-DD".to_string(),
            number_format: "en-US".to_string(),
            chart_preferences: ChartPreferences::default(),
        }
    }
}

impl Default for ChartPreferences {
    fn default() -> Self {
        Self {
            default_chart_type: "line".to_string(),
            show_data_points: true,
            show_grid: true,
            animations_enabled: true,
            color_scheme: "default".to_string(),
        }
    }
}

impl Default for ReportPreferences {
    fn default() -> Self {
        Self {
            default_date_range_days: 365, // 1 year
            auto_refresh_interval: None,
            include_inactive_accounts: false,
            default_export_format: "pdf".to_string(),
            report_settings: HashMap::new(),
        }
    }
}

/// User preferences manager
pub struct PreferencesManager {
    preferences_path: PathBuf,
    preferences: UserPreferences,
}

impl PreferencesManager {
    /// Create a new preferences manager
    pub async fn new() -> Result<Self> {
        let preferences_path = get_preferences_path()?;
        
        // Ensure the preferences directory exists
        if let Some(parent) = preferences_path.parent() {
            fs::create_dir_all(parent).await?;
        }
        
        // Load existing preferences or create defaults
        let preferences = if preferences_path.exists() {
            Self::load_preferences_from_file(&preferences_path).await?
        } else {
            UserPreferences::default()
        };
        
        Ok(Self {
            preferences_path,
            preferences,
        })
    }
    
    /// Get current user preferences
    pub fn get_preferences(&self) -> &UserPreferences {
        &self.preferences
    }
    
    /// Update user preferences
    pub async fn update_preferences(&mut self, preferences: UserPreferences) -> Result<()> {
        let mut updated_preferences = preferences;
        updated_preferences.last_updated = Utc::now();
        
        self.save_preferences(&updated_preferences).await?;
        self.preferences = updated_preferences;
        
        Ok(())
    }
    
    /// Get selected account IDs
    pub fn get_selected_accounts(&self) -> &[i64] {
        &self.preferences.selected_accounts
    }
    
    /// Update selected account IDs
    pub async fn update_selected_accounts(&mut self, account_ids: Vec<i64>) -> Result<()> {
        self.preferences.selected_accounts = account_ids;
        self.preferences.last_updated = Utc::now();
        self.save_preferences(&self.preferences).await?;
        Ok(())
    }
    
    /// Add account to selection
    pub async fn add_selected_account(&mut self, account_id: i64) -> Result<()> {
        if !self.preferences.selected_accounts.contains(&account_id) {
            self.preferences.selected_accounts.push(account_id);
            self.preferences.last_updated = Utc::now();
            self.save_preferences(&self.preferences).await?;
        }
        Ok(())
    }
    
    /// Remove account from selection
    pub async fn remove_selected_account(&mut self, account_id: i64) -> Result<()> {
        self.preferences.selected_accounts.retain(|&id| id != account_id);
        self.preferences.last_updated = Utc::now();
        self.save_preferences(&self.preferences).await?;
        Ok(())
    }
    
    /// Update UI preferences
    pub async fn update_ui_preferences(&mut self, ui_prefs: UiPreferences) -> Result<()> {
        self.preferences.ui_preferences = ui_prefs;
        self.preferences.last_updated = Utc::now();
        self.save_preferences(&self.preferences).await?;
        Ok(())
    }
    
    /// Update report preferences
    pub async fn update_report_preferences(&mut self, report_prefs: ReportPreferences) -> Result<()> {
        self.preferences.report_preferences = report_prefs;
        self.preferences.last_updated = Utc::now();
        self.save_preferences(&self.preferences).await?;
        Ok(())
    }
    
    /// Export preferences to JSON string
    pub fn export_preferences(&self) -> Result<String> {
        serde_json::to_string_pretty(&self.preferences)
            .map_err(|e| anyhow!("Failed to export preferences: {}", e))
    }
    
    /// Import preferences from JSON string
    pub async fn import_preferences(&mut self, json_data: &str) -> Result<()> {
        let imported_preferences: UserPreferences = serde_json::from_str(json_data)
            .map_err(|e| anyhow!("Failed to parse imported preferences: {}", e))?;
        
        // Validate the imported preferences
        validate_preferences(&imported_preferences)?;
        
        // Update with current timestamp
        let mut updated_preferences = imported_preferences;
        updated_preferences.last_updated = Utc::now();
        
        self.save_preferences(&updated_preferences).await?;
        self.preferences = updated_preferences;
        
        info!("Preferences imported successfully");
        Ok(())
    }
    
    /// Reset preferences to defaults
    pub async fn reset_preferences(&mut self) -> Result<()> {
        let default_preferences = UserPreferences::default();
        self.save_preferences(&default_preferences).await?;
        self.preferences = default_preferences;
        info!("Preferences reset to defaults");
        Ok(())
    }
    
    /// Save preferences to file
    async fn save_preferences(&self, preferences: &UserPreferences) -> Result<()> {
        let content = serde_json::to_string_pretty(preferences)
            .map_err(|e| anyhow!("Failed to serialize preferences: {}", e))?;
        
        // Write to temporary file first, then rename for atomic operation
        let temp_path = self.preferences_path.with_extension("tmp");
        fs::write(&temp_path, content).await?;
        fs::rename(&temp_path, &self.preferences_path).await?;
        
        debug!("Preferences saved to: {:?}", self.preferences_path);
        Ok(())
    }
    
    /// Load preferences from file
    async fn load_preferences_from_file(path: &Path) -> Result<UserPreferences> {
        let content = fs::read_to_string(path).await?;
        let preferences: UserPreferences = serde_json::from_str(&content)
            .map_err(|e| anyhow!("Failed to parse preferences file: {}", e))?;
        
        // Validate loaded preferences
        validate_preferences(&preferences)?;
        
        debug!("Preferences loaded from: {:?}", path);
        Ok(preferences)
    }
    
    /// Get preferences file path
    pub fn preferences_path(&self) -> &Path {
        &self.preferences_path
    }
    
    /// Check if preferences file exists
    pub fn preferences_exist(&self) -> bool {
        self.preferences_path.exists()
    }
}

/// Validate user preferences
fn validate_preferences(preferences: &UserPreferences) -> Result<()> {
    // Validate theme
    let valid_themes = ["light", "dark", "auto"];
    if !valid_themes.contains(&preferences.ui_preferences.theme.as_str()) {
        return Err(anyhow!("Invalid theme: {}", preferences.ui_preferences.theme));
    }
    
    // Validate currency code (basic check)
    if preferences.ui_preferences.default_currency.len() != 3 {
        return Err(anyhow!("Invalid currency code: {}", preferences.ui_preferences.default_currency));
    }
    
    // Validate date range
    if preferences.report_preferences.default_date_range_days == 0 {
        return Err(anyhow!("Default date range must be greater than 0"));
    }
    
    if preferences.report_preferences.default_date_range_days > 365 * 10 {
        return Err(anyhow!("Default date range should not exceed 10 years"));
    }
    
    // Validate export format
    let valid_formats = ["pdf", "csv", "json"];
    if !valid_formats.contains(&preferences.report_preferences.default_export_format.as_str()) {
        return Err(anyhow!("Invalid export format: {}", preferences.report_preferences.default_export_format));
    }
    
    // Validate chart type
    let valid_chart_types = ["line", "bar", "area"];
    if !valid_chart_types.contains(&preferences.ui_preferences.chart_preferences.default_chart_type.as_str()) {
        return Err(anyhow!("Invalid chart type: {}", preferences.ui_preferences.chart_preferences.default_chart_type));
    }
    
    Ok(())
}

/// Get the path to the preferences file
fn get_preferences_path() -> Result<PathBuf> {
    // Try environment variable first
    if let Ok(path) = std::env::var("FIREFLY_REPORTING_PREFERENCES_PATH") {
        return Ok(PathBuf::from(path));
    }
    
    // Try XDG config directory
    if let Ok(xdg_config) = std::env::var("XDG_CONFIG_HOME") {
        return Ok(PathBuf::from(xdg_config).join("firefly-reporting").join("preferences.json"));
    }
    
    // Try home directory
    if let Ok(home) = std::env::var("HOME") {
        return Ok(PathBuf::from(home).join(".config").join("firefly-reporting").join("preferences.json"));
    }
    
    // Fallback to current directory
    Ok(PathBuf::from("firefly-reporting-preferences.json"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    
    #[tokio::test]
    async fn test_preferences_roundtrip() {
        let temp_dir = tempdir().unwrap();
        let prefs_path = temp_dir.path().join("test_preferences.json");
        
        let mut manager = PreferencesManager::new().await.unwrap();
        manager.preferences_path = prefs_path;
        
        // Update preferences
        let mut prefs = UserPreferences::default();
        prefs.selected_accounts = vec![1, 2, 3];
        prefs.ui_preferences.theme = "dark".to_string();
        prefs.report_preferences.default_date_range_days = 180;
        
        manager.update_preferences(prefs.clone()).await.unwrap();
        
        // Create new manager and verify preferences are loaded
        let mut new_manager = PreferencesManager::new().await.unwrap();
        new_manager.preferences_path = manager.preferences_path.clone();
        new_manager.preferences = PreferencesManager::load_preferences_from_file(&manager.preferences_path).await.unwrap();
        
        assert_eq!(new_manager.preferences.selected_accounts, vec![1, 2, 3]);
        assert_eq!(new_manager.preferences.ui_preferences.theme, "dark");
        assert_eq!(new_manager.preferences.report_preferences.default_date_range_days, 180);
    }
    
    #[tokio::test]
    async fn test_account_selection() {
        let temp_dir = tempdir().unwrap();
        let prefs_path = temp_dir.path().join("test_account_selection.json");
        
        let mut manager = PreferencesManager::new().await.unwrap();
        manager.preferences_path = prefs_path;
        
        // Start with clean preferences
        manager.reset_preferences().await.unwrap();
        
        // Add accounts
        manager.add_selected_account(1).await.unwrap();
        manager.add_selected_account(2).await.unwrap();
        manager.add_selected_account(1).await.unwrap(); // Duplicate should be ignored
        
        assert_eq!(manager.get_selected_accounts(), &[1, 2]);
        
        // Remove account
        manager.remove_selected_account(1).await.unwrap();
        assert_eq!(manager.get_selected_accounts(), &[2]);
        
        // Update all accounts
        manager.update_selected_accounts(vec![3, 4, 5]).await.unwrap();
        assert_eq!(manager.get_selected_accounts(), &[3, 4, 5]);
    }
    
    #[tokio::test]
    async fn test_export_import() {
        let temp_dir = tempdir().unwrap();
        let prefs_path = temp_dir.path().join("test_export_import.json");
        
        let mut manager = PreferencesManager::new().await.unwrap();
        manager.preferences_path = prefs_path;
        
        // Start with clean preferences
        manager.reset_preferences().await.unwrap();
        
        // Set up some preferences
        manager.update_selected_accounts(vec![1, 2, 3]).await.unwrap();
        let mut ui_prefs = UiPreferences::default();
        ui_prefs.theme = "dark".to_string();
        manager.update_ui_preferences(ui_prefs).await.unwrap();
        
        // Export preferences
        let exported = manager.export_preferences().unwrap();
        assert!(exported.contains("\"theme\": \"dark\""));
        assert!(exported.contains("[1, 2, 3]"));
        
        // Reset and import
        manager.reset_preferences().await.unwrap();
        assert_eq!(manager.get_selected_accounts(), &[] as &[i64]);
        
        manager.import_preferences(&exported).await.unwrap();
        assert_eq!(manager.get_selected_accounts(), &[1, 2, 3]);
        assert_eq!(manager.preferences.ui_preferences.theme, "dark");
    }
    
    #[test]
    fn test_preferences_validation() {
        let mut prefs = UserPreferences::default();
        
        // Valid preferences should pass
        assert!(validate_preferences(&prefs).is_ok());
        
        // Invalid theme
        prefs.ui_preferences.theme = "invalid".to_string();
        assert!(validate_preferences(&prefs).is_err());
        prefs.ui_preferences.theme = "dark".to_string();
        
        // Invalid currency
        prefs.ui_preferences.default_currency = "INVALID".to_string();
        assert!(validate_preferences(&prefs).is_err());
        prefs.ui_preferences.default_currency = "USD".to_string();
        
        // Invalid date range
        prefs.report_preferences.default_date_range_days = 0;
        assert!(validate_preferences(&prefs).is_err());
        prefs.report_preferences.default_date_range_days = 365 * 20; // Too long
        assert!(validate_preferences(&prefs).is_err());
        prefs.report_preferences.default_date_range_days = 365;
        
        // Should be valid again
        assert!(validate_preferences(&prefs).is_ok());
    }
}