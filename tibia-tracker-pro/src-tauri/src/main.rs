mod state;
mod fs;
mod drive;

use state::{AppState, Profile, Trade, TradeType, WalletEntry, TradeTemplate, Stats, SyncStatus};
use fs as profile_fs;
use drive::{get_auth_url, upload_to_drive, get_sync_status as drive_get_sync_status};
use tauri::State;
use std::sync::Mutex;
use uuid::Uuid;
use chrono::Utc;

/// Get list of available profiles
#[tauri::command]
pub fn get_profiles(app_state: State<Mutex<AppState>>) -> Result<Vec<String>, String> {
    let state = app_state.lock().map_err(|e| e.to_string())?;
    profile_fs::list_profiles(state.profiles_dir.as_deref())
}

/// Get a specific profile's data
#[tauri::command]
pub fn get_profile(name: String, app_state: State<Mutex<AppState>>) -> Result<Profile, String> {
    let state = app_state.lock().map_err(|e| e.to_string())?;
    let mut profile = profile_fs::load_profile(&name, state.profiles_dir.as_deref())?;
    
    // Update current profile in state
    drop(state);
    let mut state = app_state.lock().map_err(|e| e.to_string())?;
    state.current_profile = Some(name.clone());
    
    Ok(profile)
}

/// Save a profile to disk
#[tauri::command]
pub fn save_profile(profile: Profile, app_state: State<Mutex<AppState>>) -> Result<(), String> {
    let state = app_state.lock().map_err(|e| e.to_string())?;
    profile_fs::save_profile(&profile, state.profiles_dir.as_deref())
}

/// Delete a profile
#[tauri::command]
pub fn delete_profile(name: String, app_state: State<Mutex<AppState>>) -> Result<(), String> {
    let state = app_state.lock().map_err(|e| e.to_string())?;
    profile_fs::delete_profile(&name, state.profiles_dir.as_deref())
}

/// Register a new trade operation
#[tauri::command]
pub fn register_trade(
    profile_name: String,
    item: String,
    trade_type: TradeType,
    quantity: u32,
    price: u64,
    app_state: State<Mutex<AppState>>,
) -> Result<Profile, String> {
    let state = app_state.lock().map_err(|e| e.to_string())?;
    let mut profile = profile_fs::load_profile(&profile_name, state.profiles_dir.as_deref())?;
    
    let total = (quantity as u64) * price;
    let fee_rate = 0.02; // 2% market fee
    let fee = (total as f64) * fee_rate;
    
    let (net, profit) = match trade_type {
        TradeType::Buy => {
            // Buying: no immediate profit, just cost
            let net = total + (fee as u64);
            (net, -(net as i64))
        }
        TradeType::Sell => {
            // Selling: calculate profit based on wallet avg cost
            let net = total - (fee as u64);
            let wallet_entry = profile.wallet.get(&item);
            let cost_basis = wallet_entry
                .map(|w| (w.avg_cost as u64) * (quantity as u64))
                .unwrap_or(0);
            (net, (net as i64) - (cost_basis as i64))
        }
    };
    
    let trade = Trade {
        id: Uuid::new_v4().to_string(),
        item: item.clone(),
        trade_type: trade_type.clone(),
        quantity,
        price,
        total,
        fee,
        net,
        profit,
        timestamp: Utc::now(),
    };
    
    // Update wallet
    match trade_type {
        TradeType::Buy => {
            let entry = profile.wallet.entry(item.clone()).or_insert_with(|| WalletEntry {
                item: item.clone(),
                quantity: 0,
                avg_cost: 0,
                total_cost: 0,
            });
            
            let new_total_cost = entry.total_cost + total;
            let new_quantity = entry.quantity + quantity;
            entry.quantity = new_quantity;
            entry.total_cost = new_total_cost;
            entry.avg_cost = if new_quantity > 0 {
                new_total_cost / (new_quantity as u64)
            } else {
                0
            };
        }
        TradeType::Sell => {
            if let Some(entry) = profile.wallet.get_mut(&item) {
                if entry.quantity >= quantity {
                    entry.quantity -= quantity;
                    if entry.quantity == 0 {
                        profile.wallet.remove(&item);
                    }
                } else {
                    return Err("Not enough items in wallet to sell".to_string());
                }
            } else {
                return Err("Item not found in wallet".to_string());
            }
        }
    }
    
    profile.trades.insert(0, trade);
    profile.modified_at = Utc::now();
    
    // Auto-save after trade
    profile_fs::save_profile(&profile, state.profiles_dir.as_deref())?;
    
    Ok(profile)
}

/// Set custom save directory
#[tauri::command]
pub fn set_save_dir(path: String, app_state: State<Mutex<AppState>>) -> Result<(), String> {
    profile_fs::set_save_directory(&path)?;
    
    let mut state = app_state.lock().map_err(|e| e.to_string())?;
    state.profiles_dir = Some(path);
    
    Ok(())
}

/// Initialize Google Drive OAuth flow - returns auth URL
#[tauri::command]
pub fn init_drive_auth() -> String {
    get_auth_url()
}

/// Trigger sync to Google Drive
#[tauri::command]
pub async fn trigger_sync(
    profile_name: String,
    access_token: String,
    file_id: Option<String>,
    app_state: State<Mutex<AppState>>,
) -> Result<SyncStatus, String> {
    let state = app_state.lock().map_err(|e| e.to_string())?;
    let profile = profile_fs::load_profile(&profile_name, state.profiles_dir.as_deref())?;
    
    let content = serde_json::to_string_pretty(&profile)
        .map_err(|e| format!("Failed to serialize profile: {}", e))?;
    
    let response = upload_to_drive(&access_token, &profile_name, &content, file_id.as_deref())
        .await?;
    
    drop(state);
    let mut state = app_state.lock().map_err(|e| e.to_string())?;
    state.last_sync = Some(Utc::now());
    state.is_syncing = false;
    
    Ok(SyncStatus {
        connected: true,
        last_sync: response.modified_time,
        file_id: Some(response.id),
        file_modified: response.modified_time,
    })
}

/// Get current sync status
#[tauri::command]
pub async fn get_sync_status(
    profile_name: String,
    access_token: Option<String>,
    app_state: State<Mutex<AppState>>,
) -> Result<SyncStatus, String> {
    let state = app_state.lock().map_err(|e| e.to_string())?;
    Ok(drive_get_sync_status(access_token.as_deref(), &profile_name).await)
}

/// Export profile to JSON file
#[tauri::command]
pub fn export_json(profile_name: String, dest_path: String, app_state: State<Mutex<AppState>>) -> Result<(), String> {
    let state = app_state.lock().map_err(|e| e.to_string())?;
    let profile = profile_fs::load_profile(&profile_name, state.profiles_dir.as_deref())?;
    profile_fs::export_backup(&profile, &dest_path)
}

/// Import profile from JSON file
#[tauri::command]
pub fn import_json(source_path: String, profile_name: String, app_state: State<Mutex<AppState>>) -> Result<Profile, String> {
    let state = app_state.lock().map_err(|e| e.to_string())?;
    let mut profile = profile_fs::import_backup(&source_path)?;
    profile.name = profile_name.clone();
    profile.modified_at = Utc::now();
    profile_fs::save_profile(&profile, state.profiles_dir.as_deref())?;
    Ok(profile)
}

/// Calculate stats for a profile
#[tauri::command]
pub fn calculate_stats(profile: Profile) -> Stats {
    let total_trades = profile.trades.len();
    let mut total_profit: i64 = 0;
    let mut total_volume: u64 = 0;
    let mut wins = 0;
    let mut best_trade: Option<Trade> = None;
    let mut worst_trade: Option<Trade> = None;
    
    for trade in &profile.trades {
        total_profit += trade.profit;
        total_volume += trade.total;
        
        if trade.profit > 0 {
            wins += 1;
        }
        
        // Only consider sell trades for best/worst
        if trade.trade_type == TradeType::Sell {
            match &best_trade {
                None => best_trade = Some(trade.clone()),
                Some(best) => {
                    if trade.profit > best.profit {
                        best_trade = Some(trade.clone());
                    }
                }
            }
            
            match &worst_trade {
                None => worst_trade = Some(trade.clone()),
                Some(worst) => {
                    if trade.profit < worst.profit {
                        worst_trade = Some(trade.clone());
                    }
                }
            }
        }
    }
    
    let win_rate = if total_trades > 0 {
        (wins as f64) / (total_trades as f64) * 100.0
    } else {
        0.0
    };
    
    Stats {
        total_trades,
        total_profit,
        total_volume,
        win_rate,
        best_trade,
        worst_trade,
    }
}

/// Create a new profile
#[tauri::command]
pub fn create_profile(name: String, app_state: State<Mutex<AppState>>) -> Result<Profile, String> {
    let state = app_state.lock().map_err(|e| e.to_string())?;
    let mut profile = Profile::new(name.clone());
    profile_fs::save_profile(&profile, state.profiles_dir.as_deref())?;
    Ok(profile)
}

/// Save a trade template
#[tauri::command]
pub fn save_template(
    profile_name: String,
    name: String,
    item: String,
    trade_type: TradeType,
    quantity: u32,
    price: u64,
    app_state: State<Mutex<AppState>>,
) -> Result<Profile, String> {
    let state = app_state.lock().map_err(|e| e.to_string())?;
    let mut profile = profile_fs::load_profile(&profile_name, state.profiles_dir.as_deref())?;
    
    let template = TradeTemplate {
        id: Uuid::new_v4().to_string(),
        name,
        item,
        trade_type,
        quantity,
        price,
        created_at: Utc::now(),
    };
    
    profile.templates.push(template);
    profile.modified_at = Utc::now();
    
    profile_fs::save_profile(&profile, state.profiles_dir.as_deref())?;
    
    Ok(profile)
}

/// Delete a trade template
#[tauri::command]
pub fn delete_template(
    profile_name: String,
    template_id: String,
    app_state: State<Mutex<AppState>>,
) -> Result<Profile, String> {
    let state = app_state.lock().map_err(|e| e.to_string())?;
    let mut profile = profile_fs::load_profile(&profile_name, state.profiles_dir.as_deref())?;
    
    profile.templates.retain(|t| t.id != template_id);
    profile.modified_at = Utc::now();
    
    profile_fs::save_profile(&profile, state.profiles_dir.as_deref())?;
    
    Ok(profile)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_log::Builder::new().build())
        .manage(Mutex::new(AppState::default()))
        .invoke_handler(tauri::generate_handler![
            get_profiles,
            get_profile,
            save_profile,
            delete_profile,
            create_profile,
            register_trade,
            set_save_dir,
            init_drive_auth,
            trigger_sync,
            get_sync_status,
            export_json,
            import_json,
            calculate_stats,
            save_template,
            delete_template,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
