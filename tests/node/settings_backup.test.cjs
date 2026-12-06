// GarlicTransfer Enhanced: settings export and import.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { JSDOM } = require('jsdom');
const { buildBackup, readBackup } = require('../../electron/enhanced/settings_backup.cjs');

const settings = {
  serverUrl: 'https://garlicsaves.com', proxyUrl: '', workerKey: 'SECRET-KEY', installationId: 'install-1', authorizedUser: 'me@example.com',
  oracleHost: '192.168.1.42', oraclePort: 9022, hardware: 1, output: '/old-pc/Saves', assets: '/old-pc/Saves', uiLayout: 'cmp',
  jbFirmwareLimit: '10.01', uiLanguage: 'fr', youtubeMode: true, rememberPairing: true, userId: '11223344', interface: 'eth0',
};

test('the file holds the settings, accounts and window choices, never the key, authorization or session fields', () => {
  const backup = buildBackup({ settings, accounts: [{ id: '0102030405060708', name: 'Main' }, { id: 'nope', name: 'Bad' }],
    preferences: { 'gte.log.filter': 'errors', 'gte.guide.start.hidden': '1', 'gte.started': '1', 'theme': 'x' }, appVersion: '0.4.40' });
  const text = JSON.stringify(backup);
  for (const secret of ['SECRET-KEY', 'install-1', 'me@example.com', '11223344', 'eth0']) assert.ok(!text.includes(secret), secret);
  assert.deepEqual(backup.accounts, [{ id: '0102030405060708', name: 'Main' }]);
  assert.deepEqual(Object.keys(backup.preferences).sort(), ['gte.guide.start.hidden', 'gte.log.filter']);
  assert.equal(backup.settings.uiLayout, 'cmp');
});

test('an import keeps valid values only and skips saves folders missing on this PC', () => {
  const backup = buildBackup({ settings, accounts: [{ id: 'A1B2C3D4E5F60708', name: 'Second\u0007 PSN' }] });
  backup.settings.serverUrl = 'http://evil.example';
  backup.settings.oraclePort = 70000;
  backup.settings.uiLayout = '../skin';
  backup.preferences = { 'gte.autoDiscover': '0', 'gte.seenVersion': '9.9.9' };
  const read = readBackup(JSON.stringify(backup), { exists: folder => folder === '/old-pc/Saves' ? false : true });
  assert.equal(read.settings.serverUrl, undefined);
  assert.equal(read.settings.oraclePort, undefined);
  assert.equal(read.settings.uiLayout, undefined);
  assert.equal(read.settings.jbFirmwareLimit, '10.01');
  assert.equal(read.settings.youtubeMode, true);
  assert.equal(read.settings.output, undefined);
  assert.deepEqual(read.skippedPaths, ['/old-pc/Saves']);
  assert.deepEqual(read.accounts, [{ id: 'a1b2c3d4e5f60708', name: 'Second PSN' }]);
  assert.deepEqual(read.preferences, { 'gte.autoDiscover': '0' });
  assert.throws(() => readBackup('{"format":"other"}'), /not a GarlicTransfer Enhanced settings file/);
  assert.throws(() => readBackup('not json'), /not a GarlicTransfer Enhanced settings file/);
  assert.throws(() => readBackup(JSON.stringify({ ...backup, version: 2 })), /newer version/);
});

test('the Settings card exports the window choices and applies them on import', async () => {
  const dom = new JSDOM(`<button id="settingsExportBtn"></button><button id="settingsImportBtn"></button><p id="settingsBackupStatus"></p>`,
    { url: 'http://localhost/' });
  const { window } = dom;
  global.window = window; global.document = window.document;
  try {
    window.localStorage.setItem('gte.log.filter', 'errors');
    window.localStorage.setItem('unrelated', 'x');
    const calls = [];
    window.garlicEnhanced = {
      exportSettings: async preferences => { calls.push(['export', preferences]); return { file: '/docs/settings.json', accounts: 2 }; },
      importSettings: async () => ({ preferences: { 'gte.autoDiscover': '0' }, accounts: 1, skippedPaths: [] }),
      reloadWindow: async () => calls.push(['reload']),
    };
    window.setTimeout = (callback) => { callback(); return 1; };
    window.eval(fs.readFileSync(path.join(__dirname, '../../electron/enhanced/ui.js'), 'utf8'));
    window.GarlicEnhancedUi.wireSettingsBackup(window.garlicEnhanced, window.localStorage);
    window.document.getElementById('settingsExportBtn').click();
    await new Promise(resolve => setImmediate(resolve));
    assert.deepEqual(calls[0], ['export', { 'gte.log.filter': 'errors' }]);
    assert.match(window.document.getElementById('settingsBackupStatus').textContent, /2 PSN account/);
    window.document.getElementById('settingsImportBtn').click();
    await new Promise(resolve => setImmediate(resolve));
    assert.equal(window.localStorage.getItem('gte.autoDiscover'), '0');
    assert.match(window.document.getElementById('settingsBackupStatus').textContent, /imported, with 1 PSN account/);
  } finally {
    delete global.window; delete global.document;
    dom.window.close();
  }
});
