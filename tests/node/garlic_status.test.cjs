// GarlicTransfer Enhanced: GarlicSaves queue and workers online.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { JSDOM } = require('jsdom');
const { parseStats, level, createStatusReader } = require('../../electron/enhanced/garlic_status.cjs');

const NOW = Date.UTC(2026, 11, 6, 12, 0, 0);
const sample = (queued, workers) => ({ queued, workers_online: workers, online_now: 40, stats: { rate: '97.5%', done: 10, failed: 1, total: 11, spm: 2 },
  timestamp: NOW / 1000 - 30 });

test('the load rule matches the iOS port', () => {
  assert.equal(level(0, 0), 'down');
  assert.equal(level(1, 4), 'ok');
  assert.equal(level(2, 4), 'busy');
  const parsed = parseStats(sample(3, 12), NOW);
  assert.deepEqual({ ...parsed, updated: undefined, details: undefined }, { queued: 3, workersOnline: 12, onlineNow: 40, successRate: '97.5%', updated: undefined, fresh: true, level: 'ok', details: undefined });
  assert.deepEqual(parsed.details.totals, { done: 10, failed: 1, total: 11, perMinute: 2, rate: '97.5%' });
  assert.equal(parseStats({ ...sample(3, 12), timestamp: NOW / 1000 - 3600 }, NOW).fresh, false);
  assert.throws(() => parseStats({ queued: -1, workers_online: 2 }, NOW), /does not understand/);
  assert.throws(() => parseStats(null, NOW), /does not understand/);
});

test('the reader asks the configured HTTPS server once a minute at most', async () => {
  const urls = [];
  let clock = NOW;
  const reader = createStatusReader({
    fetchImpl: async url => { urls.push(url); return { ok: true, status: 200, text: async () => JSON.stringify(sample(5, 2)) }; },
    serverUrl: () => 'https://garlicsaves.com/some/path', now: () => clock,
  });
  assert.equal((await reader.read()).level, 'busy');
  await reader.read();
  assert.deepEqual(urls, ['https://garlicsaves.com/api/v1/stats']);
  clock += 61000;
  await reader.read();
  await reader.read({ force: true });
  assert.equal(urls.length, 3);
  const plain = createStatusReader({ fetchImpl: async url => { urls.push(url); return { ok: false, status: 503, text: async () => '' }; },
    serverUrl: () => 'http://example.test', now: () => clock });
  await assert.rejects(plain.read(), /HTTP 503/);
  assert.equal(urls.at(-1), 'https://garlicsaves.com/api/v1/stats', 'never plain HTTP');
});

test('the sidebar shows the load and a busy GarlicSaves is noted when a transfer starts', async () => {
  const dom = new JSDOM(`<input id="useRemoteOracle" type="checkbox" checked>
    <button id="garlicStatus" hidden><span id="garlicStatusDetail"></span></button><div id="log"></div>`, { url: 'http://localhost/' });
  const { window } = dom;
  global.window = window; global.document = window.document;
  try {
    window.eval(fs.readFileSync(path.join(__dirname, '../../electron/enhanced/activity_log.js'), 'utf8'));
    window.eval(fs.readFileSync(path.join(__dirname, '../../electron/enhanced/ui.js'), 'utf8'));
    let status = { queued: 9, workersOnline: 3, level: 'busy' };
    const api = { garlicStatus: async () => status };
    const ui = window.GarlicEnhancedUi;
    ui.wireGarlicStatus(api, { setTimer: () => 0, log: window.GarlicActivityLog });
    const badge = window.document.getElementById('garlicStatus');
    badge.click();
    await new Promise(resolve => setImmediate(resolve));
    assert.equal(badge.hidden, false);
    assert.equal(badge.dataset.level, 'busy');
    assert.equal(window.document.getElementById('garlicStatusDetail').textContent, 'Busy: 9 waiting, 3 workers');
    const log = window.document.getElementById('log');
    window.GarlicActivityLog.section(log, { raw: 'Upload', text: 'Upload' });
    await new Promise(resolve => setImmediate(resolve));
    assert.match(log.lastElementChild.textContent, /9 job\(s\) waiting for 3 worker\(s\)/);
    status = { error: 'offline' };
    window.document.getElementById('useRemoteOracle').checked = false;
    window.document.getElementById('useRemoteOracle').dispatchEvent(new window.Event('change'));
    await new Promise(resolve => setImmediate(resolve));
    assert.equal(badge.hidden, true, 'hidden while a jailbroken PS5 makes the keys');
    assert.deepEqual(ui.garlicStatusText({ error: 'x' }).level, 'unknown');
  } finally {
    delete global.window; delete global.document;
    dom.window.close();
  }
});

const FULL = {
  queued: 6, workers_online: 4, online_now: 37, total_users: 12840, users_per_day: 142.6, wau: 2210, weekly_jobs: 18311,
  stats: { done: 401233, failed: 9817, total: 411050, spm: 3.6, rate: '97.6%' },
  op_stats: [
    { operation: 'decrypt', done: '120000', failed: '2100', total: '122100', rate: '98.3%' },
    { operation: 'ppr_derive', done: '200000', failed: '5000', total: '205000', rate: '97.6%' },
    { operation: 'bogus', done: '9', failed: '1', total: '5', rate: '50%' },
    { operation: 'decrypt', done: '1', failed: '0', total: '1', rate: '100%' },
  ],
  timestamp: NOW / 1000 - 90,
};

test('the details of /api/v1/stats are read like the iOS dashboard, and wrong values are left out', () => {
  const { parseDetails } = require('../../electron/enhanced/garlic_status.cjs');
  const details = parseDetails(FULL);
  assert.equal(details.totalUsers, 12840);
  assert.equal(details.usersPerDay, 142.6);
  assert.deepEqual(details.operations.map(item => item.operation), ['ppr_derive', 'decrypt'], 'sorted, invalid and duplicate rows dropped');
  const broken = parseDetails({ total_users: -4, users_per_day: 'x', stats: { done: 9, failed: 0, total: 3, rate: '120%' }, op_stats: 'nope' });
  assert.equal(broken.totalUsers, null);
  assert.equal(broken.usersPerDay, null);
  assert.equal(broken.totals.done, null);
  assert.equal(broken.totals.rate, '');
  assert.deepEqual(broken.operations, []);
});

test('the statistics panel draws the load, the tiles and the jobs by operation, and keeps old values when a refresh fails', () => {
  const { render } = require('../../electron/enhanced/garlic_stats_view.js');
  const dom = new JSDOM('<div id="panel"></div>');
  const panel = dom.window.document.getElementById('panel');
  const status = parseStats(FULL, NOW);
  render(panel, status, { language: 'en', now: NOW });
  assert.match(panel.querySelector('.gs-pill').textContent, /Busy/);
  assert.equal(panel.querySelector('.gs-pill').classList.contains('gs-busy'), true);
  assert.match(panel.querySelector('.gs-updated').textContent, /minute ago|minutes ago/);
  assert.deepEqual([...panel.querySelectorAll('.gs-tile-hero .gs-value')].map(node => node.textContent), ['6', '4', '37']);
  assert.match(panel.textContent, /About 1\.5 job\(s\) waiting per worker/);
  assert.match(panel.textContent, /12,840/);
  assert.deepEqual([...panel.querySelectorAll('.gs-op-name')].map(node => node.textContent), ['Transfer keys (PPR)', 'Decrypt']);
  assert.equal(panel.querySelector('.gs-op-fill').style.getPropertyValue('--share'), '100%');
  assert.equal(panel.querySelectorAll('svg.gs-icon').length, 10);
  render(panel, { error: 'offline' }, { language: 'en', now: NOW, previous: status });
  assert.match(panel.textContent, /Could not refresh the statistics/);
  assert.match(panel.textContent, /12,840/, 'the last values stay');
  render(panel, { error: 'offline' }, { language: 'en', now: NOW });
  assert.match(panel.textContent, /Statistics unavailable/);
  render(panel, { error: 'offline' }, { language: 'fr', now: NOW, previous: status });
  assert.match(panel.textContent, /12\s840/, 'numbers in the interface language');
  dom.window.close();
});
