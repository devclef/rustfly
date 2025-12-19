use firefly_reporting_backend::{ConfigService, UserPreferences};
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt::init();
    
    println!("=== Firefly Reporting Configuration Demo ===\n");
    
    // Create configuration service
    let config_service = ConfigService::new().await?;
    println!("✓ Configuration service initialized");
    
    // Check service status
    let status = config_service.get_service_status().await;
    println!("✓ Service configured: {}", status.configured);
    println!("✓ Ready for reports: {}", status.ready_for_reports);
    
    // Get current configuration (without sensitive data)
    {
        let config_manager = config_service.config_manager().await;
        let config = config_manager.get_config();
        
        println!("\n=== Current Configuration ===");
        println!("Database enabled: {}", config.database.enabled);
        println!("API enabled: {}", config.api.enabled);
        println!("Cache enabled: {}", config.cache.enabled);
        println!("Server host: {}", config.server.host);
        println!("Server port: {}", config.server.port);
    }
    
    // Work with user preferences
    {
        let mut preferences_manager = config_service.preferences_manager_mut().await;
        
        println!("\n=== User Preferences Demo ===");
        
        // Add some selected accounts
        preferences_manager.add_selected_account(1).await?;
        preferences_manager.add_selected_account(2).await?;
        preferences_manager.add_selected_account(3).await?;
        
        let selected_accounts = preferences_manager.get_selected_accounts();
        println!("Selected accounts: {:?}", selected_accounts);
        
        // Update UI preferences
        let mut ui_prefs = preferences_manager.get_preferences().ui_preferences.clone();
        ui_prefs.theme = "dark".to_string();
        ui_prefs.default_currency = "EUR".to_string();
        
        preferences_manager.update_ui_preferences(ui_prefs).await?;
        println!("✓ UI preferences updated");
        
        // Export preferences
        let exported = preferences_manager.export_preferences()?;
        println!("✓ Preferences exported ({} bytes)", exported.len());
    }
    
    // Test connection status
    let connection_tests = config_service.test_connections().await;
    println!("\n=== Connection Status ===");
    println!("Database: {}", connection_tests.database.to_string());
    println!("API: {}", connection_tests.api.to_string());
    println!("Cache: {}", connection_tests.cache.to_string());
    
    println!("\n=== Demo Complete ===");
    println!("Configuration system is working correctly!");
    
    Ok(())
}