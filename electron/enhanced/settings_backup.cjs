// GarlicTransfer Enhanced: export the settings to a file and import them on
// another PC (or after a reinstall).
//
// The file holds the app settings, the saved PSN accounts (name and Account
// ID) and the interface choices kept by the window (gte.* keys). It never
// holds the GarlicSaves key, this installation's authorization or the PS5
// pairings: those belong to this PC and are set up again on the other one.
const fs = require('node:fs');

const FORMAT = 'GarlicTransferEnhanced-settings';
const VERSION = 1;
// Settings copied as they are. Paths are checked on import.
const SETTINGS = [
  'useRemoteOracle', 'serverUrl', 'proxyUrl', 'oracleHost', 'oraclePort', 'hardware', 'sourcePort', 'dataPort',
  'discoveryPort', 'rememberPairing', 'uploadDisplayName', 'uiLayout', 'jbFirmwareLimit', 'uiLanguage', 'youtubeMode',
];
const PATHS = ['output', 'assets'];
// Window choices (localStorage); everything else in localStorage stays.
const PREFERENCE = /^gte\.(?:autoDiscover|log\.details|log\.filter|consoleLabels|guide\.[a-z0-9.-]+)$/i;
const preferenceLimit = key => (key === 'gte.consoleLabels' ? 8000 : 200);
const MAX_FILE = 256 * 1024;
// A value from the file is used only when it has the expected shape.
const port = value => Number.isInteger(Number(value)) && Number(value) > 0 && Number(value) < 65536;
const flag = value => typeof value === 'boolean';
const text = (limit, pattern = /^[^\x00-\x1f\x7f]*$/) => value => typeof value === 'string' && value.length <= limit && pattern.test(value);
const VALID = {
  useRemoteOracle: flag,
  serverUrl: text(200, /^https:\/\/[^\s/?#]+(?:\/[^\s]*)?$/i),
  proxyUrl: text(200, /^(?:|(?:https?|socks5?):\/\/[^\s]+)$/i),
  oracleHost: text(100, /^[0-9a-z.:[\]%-]*$/i),
  oraclePort: port,
  hardware: value => [0, 1, 2, 3].includes(Number(value)),
  sourcePort: port,
  dataPort: port,
  discoveryPort: port,
  rememberPairing: flag,
  uploadDisplayName: text(64),
  uiLayout: text(64, /^[a-z][a-z0-9-]{0,63}$/),
  jbFirmwareLimit: text(10, /^\d{1,2}\.\d{2}$/),
  uiLanguage: text(16, /^[a-z]{2,3}(?:-[A-Za-z]{2,4})?$|^auto$/),
  youtubeMode: flag,
};

// Function = Build Backup
function buildBackup({ settings = {}, accounts = [], preferences = {}, appVersion = '', now = new Date() } = {}) {
  const picked = {};
  for (const key of [...SETTINGS, ...PATHS]) if (settings[key] !== undefined) picked[key] = settings[key];
  return {
    format: FORMAT,
    version: VERSION,
    appVersion: String(appVersion || ''),
    created: now.toISOString(),
    settings: picked,
    accounts: (Array.isArray(accounts) ? accounts : [])
      .filter(account => /^[0-9a-f]{16}$/i.test(String(account?.id || '')))
      .map(account => ({ id: String(account.id).toLowerCase(), name: String(account.name || '').slice(0, 64) })),
    preferences: Object.fromEntries(Object.entries(preferences || {})
      .filter(([key, value]) => PREFERENCE.test(key) && typeof value === 'string' && value.length <= preferenceLimit(key))),
  };
}

// Function = Read Backup
// Checks a backup file and returns what can be applied on this PC.
// `exists(path)` tells whether a saves folder from the other PC exists here.
function readBackup(text, { exists = folder => { try { return fs.statSync(folder).isDirectory(); } catch { return false; } } } = {}) {
  if (typeof text !== 'string' || text.length > MAX_FILE) throw new Error('This file is not a GarlicTransfer Enhanced settings file.');
  let data;
  try { data = JSON.parse(text); } catch { throw new Error('This file is not a GarlicTransfer Enhanced settings file.'); }
  if (!data || data.format !== FORMAT || typeof data.settings !== 'object' || data.settings === null) {
    throw new Error('This file is not a GarlicTransfer Enhanced settings file.');
  }
  if (data.version !== VERSION) throw new Error('This settings file comes from a newer version of the app. Update the app first.');
  const settings = {};
  for (const key of SETTINGS) {
    const value = data.settings[key];
    if (value !== undefined && value !== null && typeof value !== 'object' && VALID[key](value)) settings[key] = value;
  }
  const skippedPaths = [];
  for (const key of PATHS) {
    const value = data.settings[key];
    if (typeof value !== 'string' || !value.trim()) continue;
    if (exists(value)) settings[key] = value;
    else skippedPaths.push(value);
  }
  const accounts = (Array.isArray(data.accounts) ? data.accounts : [])
    .filter(account => /^[0-9a-f]{16}$/i.test(String(account?.id || '')))
    .map(account => ({ id: String(account.id).toLowerCase(), name: String(account.name || '').replace(/[\x00-\x1f\x7f-\x9f]/g, '').trim().slice(0, 64) }));
  const preferences = Object.fromEntries(Object.entries(data.preferences && typeof data.preferences === 'object' ? data.preferences : {})
    .filter(([key, value]) => PREFERENCE.test(key) && typeof value === 'string' && value.length <= preferenceLimit(key)));
  return { settings, accounts, preferences, skippedPaths: [...new Set(skippedPaths)] };
}

module.exports = { buildBackup, readBackup, FORMAT, SETTINGS, PATHS };
