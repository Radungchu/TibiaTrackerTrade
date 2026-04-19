use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashMap;

/// Represents a single trade operation (buy or sell)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub id: String,
    pub item: String,
    pub trade_type: TradeType,
    pub quantity: u32,
    pub price: u64,
    pub total: u64,
    pub fee: f64,
    pub net: u64,
    pub profit: i64,
    pub timestamp: DateTime<Utc>,
}

/// Type of trade: Buy or Sell
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TradeType {
    Buy,
    Sell,
}

/// Wallet entry for tracking items owned
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletEntry {
    pub item: String,
    pub quantity: u32,
    pub avg_cost: u64,
    pub total_cost: u64,
}

/// Saved template for quick trade entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradeTemplate {
    pub id: String,
    pub name: String,
    pub item: String,
    pub trade_type: TradeType,
    pub quantity: u32,
    pub price: u64,
    pub created_at: DateTime<Utc>,
}

/// Profile data for a single server/character
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    pub trades: Vec<Trade>,
    pub wallet: HashMap<String, WalletEntry>,
    pub templates: Vec<TradeTemplate>,
    pub created_at: DateTime<Utc>,
    pub modified_at: DateTime<Utc>,
    pub save_directory: Option<String>,
}

impl Profile {
    pub fn new(name: String) -> Self {
        let now = Utc::now();
        Profile {
            name,
            trades: Vec::new(),
            wallet: HashMap::new(),
            templates: Vec::new(),
            created_at: now,
            modified_at: now,
            save_directory: None,
        }
    }
}

/// App state managed by Tauri
#[derive(Debug, Default)]
pub struct AppState {
    pub current_profile: Option<String>,
    pub profiles_dir: Option<String>,
    pub drive_token: Option<String>,
    pub last_sync: Option<DateTime<Utc>>,
    pub is_syncing: bool,
}

/// Stats calculation result
#[derive(Debug, Serialize, Deserialize)]
pub struct Stats {
    pub total_trades: usize,
    pub total_profit: i64,
    pub total_volume: u64,
    pub win_rate: f64,
    pub best_trade: Option<Trade>,
    pub worst_trade: Option<Trade>,
}

/// Sync status from Google Drive
#[derive(Debug, Serialize, Deserialize)]
pub struct SyncStatus {
    pub connected: bool,
    pub last_sync: Option<String>,
    pub file_id: Option<String>,
    pub file_modified: Option<String>,
}
