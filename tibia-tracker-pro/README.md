# 🛡️ TIBIA TRADE TRACKER PRO

**Tauri v2 + Rust + Vanilla JS Desktop Application with Radiantz HUD UI**

---

## 📋 FEATURES

- **Multi-Profile Management**: Isolated data per server/character in `~/.tibia-trade/profiles/<name>.json`
- **Profit Calculator**: Real-time calculation with ROI, break-even analysis, and color-coded results
- **Wallet Tracking**: Automatic inventory management with average cost basis
- **Trade Templates**: Save and reuse common trade configurations
- **Google Drive Sync**: Unidirectional backup (Local → Drive) with OAuth2
- **Auto-Save**: Debounced saves on every operation (3s idle)
- **Export/Import**: JSON backup and CSV export capabilities
- **Radiantz HUD UI**: Strict sci-fi aesthetic with scanlines, ticker tape, and sharp edges

---

## 🚀 QUICK START

### Prerequisites

- Node.js 18+
- Rust 1.70+
- Tauri CLI (`cargo install tauri-cli`)

### Installation

```bash
cd tibia-tracker-pro
npm install
npm run tauri dev
```

### Build for Production

```bash
npm run tauri build
```

---

## 📁 PROJECT STRUCTURE

```
tibia-tracker-pro/
├── src/
│   ├── index.html          # Radiantz HUD structure
│   ├── main.js             # Frontend logic + Tauri invocations
│   └── styles.css          # Strict Radiantz implementation
├── src-tauri/
│   ├── Cargo.toml          # Rust dependencies
│   ├── tauri.conf.json     # Tauri configuration
│   ├── build.rs            # Build script
│   └── src/
│       ├── main.rs         # Tauri setup + commands
│       ├── state.rs        # Data structures
│       ├── fs.rs           # File I/O operations
│       └── drive.rs        # Google Drive OAuth2
├── package.json
└── README.md
```

---

## 🎨 RADIANTZ UI SPECIFICATIONS

- **Background**: `#000000` (pure black)
- **Accent**: `#F5D000` (yellow)
- **Font**: `Courier New`, monospace
- **Border Radius**: `0` (sharp edges only)
- **Text Transform**: UPPERCASE with `letter-spacing`
- **Effects**: Scanline animation, ticker tape, pulsing status dots

---

## 🔧 CONFIGURATION

### Google Drive OAuth2 Setup

1. Create a project in [Google Cloud Console](https://console.cloud.google.com/)
2. Enable Google Drive API
3. Create OAuth2 credentials (Desktop app)
4. Update `src-tauri/src/drive.rs`:
   ```rust
   const CLIENT_ID: &str = "YOUR_CLIENT_ID";
   const CLIENT_SECRET: &str = "YOUR_CLIENT_SECRET";
   ```

### Custom Save Directory

Use the app's settings to configure a custom save directory via OS dialog. Default location is `~/.tibia-trade/profiles/`.

---

## 📊 PROFIT CALCULATOR MATH

```
Total Cost = Qty × Buy Price
Fee = Total Cost × 2%
Gross Revenue = Qty × Sell Price
Net Revenue = Gross Revenue - Fee
Profit = Net Revenue - Total Cost
ROI = (Profit / Total Cost) × 100
Break-Even = (Total Cost + Fee) / Qty
```

---

## 🎮 USAGE

### Creating a Profile

1. Click 📂 (Profiles) in sidebar
2. Enter profile name
3. Click CREATE

### Registering a Trade

1. Select BUY or SELL
2. Enter item name, quantity, and price
3. Click EXECUTE TRADE

### Using Profit Calculator

1. Enter buy/sell offers in calculator panel
2. View real-time profit/loss calculation
3. Click APPLY TO TRADE to populate trade form

### Syncing to Drive

1. Click 🔄 (Sync) in sidebar
2. Complete OAuth2 flow (first time only)
3. Profile uploads to Google Drive

---

## ⚠️ IMPORTANT NOTES

- **Google Drive sync is unidirectional** (Local → Drive only)
- **OAuth2 requires manual browser completion** in current implementation
- **Market fee is locked at 2%** (Tibia standard)
- **All text is UPPERCASE** per Radiantz design mandate

---

## 🛠️ TECHNOLOGIES

- **Frontend**: Vanilla JS, CSS3
- **Backend**: Rust, Tauri v2
- **Storage**: JSON files (local-first)
- **Sync**: Google Drive API v3
- **Auth**: OAuth2 with PKCE

---

## 📝 LICENSE

MIT License - See LICENSE file for details

---

## 🙏 CREDITS

- **UI Design**: Radiantz Sci-Fi HUD System
- **Framework**: Tauri Labs
- **Icons**: Unicode emoji

---

**HUNT SMART. TRADE SMARTER.** 🗡️💰
