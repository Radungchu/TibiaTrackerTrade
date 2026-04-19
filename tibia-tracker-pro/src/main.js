// Tauri v2 API imports
import { invoke } from '@tauri-apps/api/core';
import { open, save } from '@tauri-apps/plugin-dialog';

// ============================================================================
// APP STATE
// ============================================================================
let currentProfile = null;
let currentTradeType = 'buy'; // 'buy' or 'sell'
let autoSaveTimer = null;
let calcDebounceTimer = null;
let driveToken = null;
let driveFileId = null;

// Number formatter for GP values
const fmt = new Intl.NumberFormat('en-US');

// ============================================================================
// INITIALIZATION
// ============================================================================
document.addEventListener('DOMContentLoaded', async () => {
  await loadProfiles();
  setupEventListeners();
  updateCalcResult(); // Initialize calculator display
});

// ============================================================================
// EVENT LISTENERS
// ============================================================================
function setupEventListeners() {
  // Trade type toggle
  document.getElementById('btnBuy').addEventListener('click', () => setTradeType('buy'));
  document.getElementById('btnSell').addEventListener('click', () => setTradeType('sell'));
  
  // Calculator inputs with debounce
  ['calcQty', 'calcFee', 'calcBuy', 'calcSell', 'calcItem'].forEach(id => {
    document.getElementById(id).addEventListener('input', () => {
      clearTimeout(calcDebounceTimer);
      calcDebounceTimer = setTimeout(updateCalcResult, 150);
    });
  });
  
  // Apply calculator to trade
  document.getElementById('btnCalcUse').addEventListener('click', applyCalcToTrade);
  
  // Submit trade
  document.getElementById('btnSubmitTrade').addEventListener('click', submitTrade);
  
  // Save template
  document.getElementById('btnSaveTemplate').addEventListener('click', showTemplateModal);
  document.getElementById('btnConfirmSaveTemplate').addEventListener('click', confirmSaveTemplate);
  document.getElementById('btnCancelTemplate').addEventListener('click', hideTemplateModal);
  
  // Profile management
  document.getElementById('btnProfiles').addEventListener('click', showProfileModal);
  document.getElementById('btnCloseProfileModal').addEventListener('click', hideProfileModal);
  document.getElementById('btnCreateProfile').addEventListener('click', createProfile);
  
  // Sync
  document.getElementById('btnSync').addEventListener('click', triggerSync);
  
  // Export/Import
  document.getElementById('btnExportJson').addEventListener('click', exportJson);
  document.getElementById('btnImportJson').addEventListener('click', importJson);
  document.getElementById('btnExportCsv').addEventListener('click', exportCsv);
  document.getElementById('btnReset').addEventListener('click', resetApp);
}

// ============================================================================
// PROFILE MANAGEMENT
// ============================================================================
async function loadProfiles() {
  try {
    const profiles = await invoke('get_profiles');
    if (profiles.length > 0) {
      // Load first profile by default
      await loadProfile(profiles[0]);
    }
  } catch (err) {
    console.error('Failed to load profiles:', err);
  }
}

async function loadProfile(name) {
  try {
    currentProfile = await invoke('get_profile', { name });
    renderAll();
  } catch (err) {
    console.error('Failed to load profile:', err);
    alert('FAILED TO LOAD PROFILE: ' + err);
  }
}

async function showProfileModal() {
  const modal = document.getElementById('profileModal');
  const list = document.getElementById('profileList');
  
  try {
    const profiles = await invoke('get_profiles');
    list.innerHTML = profiles.map(p => `
      <div class="list-row" style="cursor:pointer;" onclick="selectProfile('${p}')">
        <span>${p.toUpperCase()}</span>
        <span class="text-acc">▶</span>
      </div>
    `).join('');
  } catch (err) {
    list.innerHTML = '<div class="list-row text-danger">ERROR LOADING PROFILES</div>';
  }
  
  modal.style.display = 'flex';
}

function hideProfileModal() {
  document.getElementById('profileModal').style.display = 'none';
}

async function selectProfile(name) {
  hideProfileModal();
  await loadProfile(name);
}

async function createProfile() {
  const input = document.getElementById('newProfileName');
  const name = input.value.trim();
  
  if (!name) {
    alert('ENTER PROFILE NAME');
    return;
  }
  
  try {
    await invoke('create_profile', { name });
    input.value = '';
    hideProfileModal();
    await loadProfile(name);
  } catch (err) {
    alert('FAILED TO CREATE PROFILE: ' + err);
  }
}

// ============================================================================
// TRADE TYPE SELECTION
// ============================================================================
function setTradeType(type) {
  currentTradeType = type;
  document.getElementById('btnBuy').classList.toggle('active', type === 'buy');
  document.getElementById('btnSell').classList.toggle('active', type === 'sell');
}

// ============================================================================
// PROFIT CALCULATOR
// ============================================================================
function updateCalcResult() {
  const qty = parseInt(document.getElementById('calcQty').value) || 1;
  const feePercent = parseFloat(document.getElementById('calcFee').value) || 2;
  const buyPrice = parseInt(document.getElementById('calcBuy').value) || 0;
  const sellPrice = parseInt(document.getElementById('calcSell').value) || 0;
  
  const resultBox = document.getElementById('calcResult');
  const useBtn = document.getElementById('btnCalcUse');
  
  if (!buyPrice && !sellPrice) {
    resultBox.style.display = 'none';
    useBtn.style.display = 'none';
    return;
  }
  
  const totalCost = qty * buyPrice;
  const fee = (totalCost * feePercent) / 100;
  const grossRevenue = qty * sellPrice;
  const netRevenue = grossRevenue - fee;
  const profit = netRevenue - totalCost;
  const roi = totalCost > 0 ? (profit / totalCost) * 100 : 0;
  const breakEven = totalCost > 0 ? (totalCost + fee) / qty : 0;
  
  const profitClass = profit >= 0 ? 'profit-positive' : 'profit-negative';
  const profitSign = profit >= 0 ? '+' : '';
  
  resultBox.style.display = 'block';
  useBtn.style.display = 'inline-block';
  
  resultBox.innerHTML = `
    <div class="result-row">
      <span class="text-sec">COST:</span>
      <span>${fmt.format(totalCost)} GP</span>
    </div>
    <div class="result-row">
      <span class="text-sec">FEE (${feePercent}%):</span>
      <span class="text-danger">-${fmt.format(Math.floor(fee))} GP</span>
    </div>
    <div class="result-row">
      <span class="text-sec">NET REVENUE:</span>
      <span>${fmt.format(Math.floor(netRevenue))} GP</span>
    </div>
    <div class="result-row">
      <span class="text-sec">PROFIT:</span>
      <span class="${profitClass}">${profitSign}${fmt.format(Math.floor(profit))} GP</span>
    </div>
    <div class="result-row">
      <span class="text-sec">ROI:</span>
      <span class="${profitClass}">${roi.toFixed(2)}%</span>
    </div>
    <div class="result-row">
      <span class="text-sec">BREAK-EVEN:</span>
      <span>${fmt.format(Math.ceil(breakEven))} GP/UNIT</span>
    </div>
  `;
}

function applyCalcToTrade() {
  const item = document.getElementById('calcItem').value;
  const qty = document.getElementById('calcQty').value;
  const sellPrice = document.getElementById('calcSell').value;
  
  if (item) document.getElementById('tradeItem').value = item;
  document.getElementById('tradeQty').value = qty;
  
  if (sellPrice) {
    document.getElementById('tradePrice').value = sellPrice;
    setTradeType('sell');
  } else {
    const buyPrice = document.getElementById('calcBuy').value;
    if (buyPrice) {
      document.getElementById('tradePrice').value = buyPrice;
      setTradeType('buy');
    }
  }
  
  document.getElementById('calcResult').style.display = 'none';
  document.getElementById('btnCalcUse').style.display = 'none';
}

// ============================================================================
// TRADE SUBMISSION
// ============================================================================
async function submitTrade() {
  if (!currentProfile) {
    alert('SELECT A PROFILE FIRST');
    return;
  }
  
  const item = document.getElementById('tradeItem').value.trim().toUpperCase();
  const qty = parseInt(document.getElementById('tradeQty').value);
  const price = parseInt(document.getElementById('tradePrice').value);
  
  if (!item || !qty || !price) {
    alert('FILL ALL FIELDS');
    return;
  }
  
  try {
    currentProfile = await invoke('register_trade', {
      profileName: currentProfile.name,
      item,
      tradeType: currentTradeType,
      quantity: qty,
      price
    });
    
    // Clear form
    document.getElementById('tradeItem').value = '';
    document.getElementById('tradePrice').value = '';
    
    renderAll();
  } catch (err) {
    alert('TRADE FAILED: ' + err);
  }
}

// ============================================================================
// TEMPLATE MANAGEMENT
// ============================================================================
function showTemplateModal() {
  document.getElementById('templateModal').style.display = 'flex';
  document.getElementById('templateName').focus();
}

function hideTemplateModal() {
  document.getElementById('templateModal').style.display = 'none';
  document.getElementById('templateName').value = '';
}

async function confirmSaveTemplate() {
  const name = document.getElementById('templateName').value.trim();
  if (!name) {
    alert('ENTER TEMPLATE NAME');
    return;
  }
  
  const item = document.getElementById('tradeItem').value.trim().toUpperCase();
  const qty = parseInt(document.getElementById('tradeQty').value) || 1;
  const price = parseInt(document.getElementById('tradePrice').value) || 0;
  
  try {
    currentProfile = await invoke('save_template', {
      profileName: currentProfile.name,
      name,
      item,
      tradeType: currentTradeType,
      quantity: qty,
      price
    });
    
    hideTemplateModal();
    renderAll();
  } catch (err) {
    alert('FAILED TO SAVE TEMPLATE: ' + err);
  }
}

async function deleteTemplate(templateId) {
  if (!confirm('DELETE THIS TEMPLATE?')) return;
  
  try {
    currentProfile = await invoke('delete_template', {
      profileName: currentProfile.name,
      templateId
    });
    renderAll();
  } catch (err) {
    alert('FAILED TO DELETE TEMPLATE: ' + err);
  }
}

function loadTemplate(template) {
  document.getElementById('tradeItem').value = template.item;
  document.getElementById('tradeQty').value = template.quantity;
  document.getElementById('tradePrice').value = template.price;
  setTradeType(template.trade_type);
}

// ============================================================================
// RENDERING
// ============================================================================
function renderAll() {
  renderStats();
  renderWallet();
  renderTemplates();
  renderHistory();
  updateDatalist();
}

function renderStats() {
  invoke('calculate_stats', { profile: currentProfile }).then(stats => {
    document.getElementById('statTotalTrades').textContent = fmt.format(stats.total_trades);
    document.getElementById('statWinRate').textContent = stats.win_rate.toFixed(1) + '% WR';
    
    const profitEl = document.getElementById('statTotalProfit');
    profitEl.textContent = fmt.format(stats.total_profit) + ' GP';
    profitEl.className = 'stat-num ' + (stats.total_profit >= 0 ? 'profit-positive' : 'profit-negative');
    
    document.getElementById('statVolume').textContent = fmt.format(stats.total_volume) + ' GP';
    
    const bestEl = document.getElementById('statBestTrade');
    if (stats.best_trade) {
      bestEl.textContent = fmt.format(stats.best_trade.profit) + ' GP';
      document.getElementById('statBestDelta').textContent = stats.best_trade.item.toUpperCase();
    } else {
      bestEl.textContent = '0 GP';
      document.getElementById('statBestDelta').textContent = '-';
    }
  });
}

function renderWallet() {
  const wallet = currentProfile.wallet || {};
  const list = document.getElementById('walletList');
  
  const items = Object.values(wallet);
  if (items.length === 0) {
    list.innerHTML = '<div class="list-row text-sec">WALLET EMPTY</div>';
    return;
  }
  
  list.innerHTML = items.map(item => `
    <div class="wallet-item">
      <span class="wallet-item-name">${item.item.toUpperCase()}</span>
      <span class="wallet-item-qty">${fmt.format(item.quantity)} @ ${fmt.format(item.avg_cost)} GP</span>
    </div>
  `).join('');
}

function renderTemplates() {
  const templates = currentProfile.templates || [];
  const list = document.getElementById('savedList');
  
  if (templates.length === 0) {
    list.innerHTML = '<div class="list-row text-sec">NO TEMPLATES</div>';
    return;
  }
  
  list.innerHTML = templates.map(t => `
    <div class="list-row">
      <div>
        <span class="text-acc">${t.name.toUpperCase()}</span>
        <span class="text-sec"> - ${t.item.toUpperCase()} ${t.trade_type === 'buy' ? '📥' : '📤'} ${fmt.format(t.quantity)} @ ${fmt.format(t.price)}</span>
      </div>
      <div class="template-actions">
        <button class="btn template-btn" onclick="loadTemplate(${JSON.stringify(t).replace(/"/g, '&quot;')})">USE</button>
        <button class="btn template-btn btn-danger" onclick="deleteTemplate('${t.id}')">✕</button>
      </div>
    </div>
  `).join('');
}

function renderHistory() {
  const trades = currentProfile.trades || [];
  const tbody = document.getElementById('historyBody');
  
  if (trades.length === 0) {
    tbody.innerHTML = '<tr><td colspan="5" class="text-sec">NO TRADES YET</td></tr>';
    return;
  }
  
  tbody.innerHTML = trades.slice(0, 50).map(trade => {
    const date = new Date(trade.timestamp).toLocaleDateString('pt-BR') + ' ' + 
                 new Date(trade.timestamp).toLocaleTimeString('pt-BR', { hour: '2-digit', minute: '2-digit' });
    const typeBadge = trade.trade_type === 'buy' 
      ? '<span class="trade-badge buy">BUY</span>' 
      : '<span class="trade-badge sell">SELL</span>';
    const profitClass = trade.profit >= 0 ? 'profit-positive' : 'profit-negative';
    const profitSign = trade.profit >= 0 ? '+' : '';
    
    return `
      <tr>
        <td class="text-sec">${date}</td>
        <td>${typeBadge}</td>
        <td>${trade.item.toUpperCase()}</td>
        <td>${fmt.format(trade.quantity)}</td>
        <td class="${profitClass}">${profitSign}${fmt.format(trade.profit)} GP</td>
      </tr>
    `;
  }).join('');
}

function updateDatalist() {
  const datalist = document.getElementById('items');
  const items = new Set();
  
  // Collect items from wallet and trades
  Object.keys(currentProfile.wallet || {}).forEach(k => items.add(k));
  (currentProfile.trades || []).forEach(t => items.add(t.item));
  (currentProfile.templates || []).forEach(t => items.add(t.item));
  
  datalist.innerHTML = Array.from(items).sort().map(item => 
    `<option value="${item}">`
  ).join('');
}

// ============================================================================
// SYNC
// ============================================================================
async function triggerSync() {
  if (!currentProfile) {
    alert('SELECT A PROFILE FIRST');
    return;
  }
  
  if (!driveToken) {
    // Init OAuth flow
    try {
      const authUrl = await invoke('init_drive_auth');
      // In production, open system browser and handle callback
      alert('OPEN BROWSER TO: ' + authUrl + '\n\nNOTE: Configure CLIENT_ID in drive.rs for full OAuth flow');
      return;
    } catch (err) {
      alert('AUTH INIT FAILED: ' + err);
      return;
    }
  }
  
  try {
    const status = await invoke('trigger_sync', {
      profileName: currentProfile.name,
      accessToken: driveToken,
      fileId: driveFileId
    });
    
    if (status.file_id) {
      driveFileId = status.file_id;
    }
    
    alert('SYNC COMPLETE\nLAST SYNC: ' + (status.last_sync || 'NOW'));
  } catch (err) {
    alert('SYNC FAILED: ' + err);
  }
}

// ============================================================================
// EXPORT/IMPORT
// ============================================================================
async function exportJson() {
  if (!currentProfile) {
    alert('SELECT A PROFILE FIRST');
    return;
  }
  
  try {
    const filePath = await save({
      title: 'BACKUP PROFILE',
      filters: [{ name: 'JSON', extensions: ['json'] }],
      defaultPath: `tibia-trade-${currentProfile.name}.json`
    });
    
    if (filePath) {
      await invoke('export_json', {
        profileName: currentProfile.name,
        destPath: filePath
      });
      alert('EXPORT SUCCESSFUL');
    }
  } catch (err) {
    alert('EXPORT FAILED: ' + err);
  }
}

async function importJson() {
  try {
    const filePath = await open({
      title: 'IMPORT PROFILE',
      filters: [{ name: 'JSON', extensions: ['json'] }]
    });
    
    if (filePath) {
      const name = prompt('PROFILE NAME FOR IMPORT:');
      if (name) {
        currentProfile = await invoke('import_json', {
          sourcePath: filePath,
          profileName: name
        });
        renderAll();
        alert('IMPORT SUCCESSFUL');
      }
    }
  } catch (err) {
    alert('IMPORT FAILED: ' + err);
  }
}

async function exportCsv() {
  if (!currentProfile) {
    alert('SELECT A PROFILE FIRST');
    return;
  }
  
  const trades = currentProfile.trades || [];
  if (trades.length === 0) {
    alert('NO TRADES TO EXPORT');
    return;
  }
  
  const csv = [
    'DATE,TYPE,ITEM,QTY,PRICE,TOTAL,FEE,NET,PROFIT',
    ...trades.map(t => [
      new Date(t.timestamp).toISOString(),
      t.trade_type,
      t.item,
      t.quantity,
      t.price,
      t.total,
      t.fee.toFixed(2),
      t.net,
      t.profit
    ].join(','))
  ].join('\n');
  
  try {
    const filePath = await save({
      title: 'EXPORT CSV',
      filters: [{ name: 'CSV', extensions: ['csv'] }],
      defaultPath: `tibia-trade-${currentProfile.name}.csv`
    });
    
    if (filePath) {
      // Write file using Tauri FS (would need plugin)
      // For now, download via blob
      const blob = new Blob([csv], { type: 'text/csv' });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = `tibia-trade-${currentProfile.name}.csv`;
      a.click();
      URL.revokeObjectURL(url);
      alert('CSV DOWNLOADED');
    }
  } catch (err) {
    alert('EXPORT FAILED: ' + err);
  }
}

async function resetApp() {
  if (!confirm('RESET ALL DATA? THIS CANNOT BE UNDONE.')) return;
  if (!confirm('ARE YOU SURE?')) return;
  
  try {
    // Delete current profile
    if (currentProfile) {
      await invoke('delete_profile', { name: currentProfile.name });
    }
    currentProfile = null;
    renderAll();
    alert('APP RESET COMPLETE');
  } catch (err) {
    alert('RESET FAILED: ' + err);
  }
}

// ============================================================================
// AUTO-SAVE DEBOUNCE
// ============================================================================
function scheduleAutoSave() {
  clearTimeout(autoSaveTimer);
  autoSaveTimer = setTimeout(async () => {
    if (currentProfile) {
      try {
        await invoke('save_profile', { profile: currentProfile });
      } catch (err) {
        console.error('Auto-save failed:', err);
      }
    }
  }, 3000);
}
