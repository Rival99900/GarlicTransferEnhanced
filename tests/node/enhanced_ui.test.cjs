const test = require('node:test');
const assert = require('node:assert/strict');
const { JSDOM } = require('jsdom');
const { PROJECT, SUPPORT_LINKS, supportLink, aboutInfo, publicSupportLinks } = require('../../electron/enhanced/project.cjs');

test('support links are a fixed list of https pages', () => {
  assert.ok(SUPPORT_LINKS.length >= 3);
  for (const link of SUPPORT_LINKS) {
    assert.equal(new URL(link.url).protocol, 'https:', link.id);
    assert.equal(supportLink(link.id), link);
  }
  assert.equal(supportLink('https://evil.example'), null);
  assert.equal(supportLink('constructor'), null);
  assert.ok(SUPPORT_LINKS.some(link => link.url === 'https://ko-fi.com/rival960'));
  assert.ok(SUPPORT_LINKS.some(link => link.url === 'https://ko-fi.com/earthonion'));
});

test('the renderer never receives support URLs', () => {
  for (const link of publicSupportLinks()) assert.deepEqual(Object.keys(link).sort(), ['detail', 'id', 'label']);
});

test('about information names the fork and its upstream base', () => {
  assert.deepEqual(aboutInfo('0.1.0'), {
    displayName: 'GarlicTransfer Enhanced',
    version: '0.1.0',
    upstreamRepository: 'earthonion/GarlicTransfer',
    upstreamVersion: PROJECT.upstreamVersion,
    updateRepository: 'Rival99900/GarlicTransferEnhanced',
  });
});

test('settings support card renders buttons that open links by id', async () => {
  const dom = new JSDOM(`<div id="supportLinks"></div><p id="supportStatus"></p><p id="aboutLine"></p>`);
  const opened = [];
  const api = {
    supportLinks: async () => publicSupportLinks(),
    about: async () => aboutInfo('0.1.0'),
    openSupport: async id => { opened.push(id); if (id === 'repository') throw new Error('blocked'); },
  };
  global.window = dom.window;
  try {
    delete require.cache[require.resolve('../../electron/enhanced/ui.js')];
    const ui = require('../../electron/enhanced/ui.js');
    assert.equal(await ui.renderSupport(api), true);
    const buttons = [...dom.window.document.querySelectorAll('.support-link')];
    assert.equal(buttons.length, SUPPORT_LINKS.length);
    assert.match(dom.window.document.getElementById('aboutLine').textContent, /based on GarlicTransfer .* by earthonion/);
    buttons[0].click();
    buttons.at(-1).click();
    await new Promise(resolve => setTimeout(resolve, 0));
    assert.deepEqual(opened, ['rival960', 'repository']);
    assert.match(dom.window.document.getElementById('supportStatus').textContent, /Could not open the link: blocked/);
  } finally {
    delete global.window;
  }
});

test('the default save library folder is named after the product', () => {
  const source = require('node:fs').readFileSync(require.resolve('../../electron/paths.cjs'), 'utf8');
  assert.match(source, new RegExp(`const LIBRARY_FOLDER = '${PROJECT.productName}';`));
});

test('the History page lists transfers, newest first, and can be cleared', async () => {
  const dom = new JSDOM(`<html lang="en"><body><button data-page="history">History</button>
    <section id="historyPage"><p id="historySummary"></p><button id="historyClearBtn">Clear history</button>
    <ol id="historyList"></ol><p id="historyEmpty">No transfer yet.</p></section></body></html>`);
  let entries = [
    { kind: 'upload', outcome: 'error', count: 1, bytes: 0, seconds: 75, finished: '2026-12-05T10:05:00.000Z',
      names: ['ASTRO BOT (PPSA01325)'], message: 'The PS5 stopped answering before any save data was sent.' },
    { kind: 'download', outcome: 'done', count: 7, bytes: 3 * 1024 * 1024, seconds: 3700, finished: '2026-12-05T09:00:00.000Z',
      names: ['A', 'B', 'C', 'D', 'E', 'F', 'G'] },
  ];
  const api = { history: async () => entries, clearHistory: async () => { entries = []; return entries; } };
  global.window = dom.window;
  try {
    delete require.cache[require.resolve('../../electron/enhanced/ui.js')];
    const ui = require('../../electron/enhanced/ui.js');
    let asked = '';
    assert.equal(ui.wireHistory(api, async message => { asked = message; return true; }), true);
    await new Promise(resolve => setTimeout(resolve, 0));
    const document = dom.window.document;
    const items = [...document.querySelectorAll('.history-item')];
    assert.equal(items.length, 2);
    assert.equal(items[0].dataset.outcome, 'error');
    assert.equal(items[0].querySelector('strong').textContent, 'Upload failed');
    assert.match(items[0].querySelector('.history-facts').textContent, /^1 save\(s\) · 1 min 15 s$/);
    assert.match(items[0].querySelector('.history-reason').textContent, /stopped answering/);
    assert.equal(items[1].querySelector('.history-facts').textContent, '7 save(s) · 3.0 MB · 1 h 1 min');
    assert.equal(items[1].querySelector('.history-names').textContent, 'A, B, C, D, E and 2 more');
    assert.equal(document.getElementById('historySummary').textContent, '2 transfer(s), 7 save(s) moved.');
    assert.equal(document.getElementById('historyEmpty').hidden, true);
    document.getElementById('historyClearBtn').click();
    await new Promise(resolve => setTimeout(resolve, 0));
    assert.match(asked, /Clear the transfer history/);
    assert.equal(document.querySelectorAll('.history-item').length, 0);
    assert.equal(document.getElementById('historyEmpty').hidden, false);
    assert.equal(document.getElementById('historyClearBtn').disabled, true);
  } finally {
    delete global.window;
  }
});

test('Export a bug report sends the log with known names hidden', async () => {
  const dom = new JSDOM(`<button id="bugReportBtn">Export a bug report</button><p id="bugReportStatus"></p>
    <div id="log">10:00 Paired with MyPS5Name at 192.168.1.20</div>`);
  const sent = [];
  global.window = dom.window;
  dom.window.GarlicPrivateText = require('../../electron/enhanced/private_text.js');
  dom.window.GarlicPrivateText.addNames(['MyPS5Name']);
  try {
    delete require.cache[require.resolve('../../electron/enhanced/ui.js')];
    const ui = require('../../electron/enhanced/ui.js');
    assert.equal(ui.wireBugReport({ bugReport: async log => { sent.push(log); return { name: 'report.zip', bytes: 2048 }; } }), true);
    dom.window.document.getElementById('bugReportBtn').click();
    await new Promise(resolve => setTimeout(resolve, 0));
    assert.deepEqual(sent, ['10:00 Paired with [hidden] at [hidden]']);
    assert.match(dom.window.document.getElementById('bugReportStatus').textContent, /report\.zip \(2\.0 KB\)/);
  } finally {
    delete global.window;
  }
});

test('the app looks for PS5s at start, except the first time and when turned off', () => {
  const dom = new JSDOM('<input id="autoDiscoverToggle" type="checkbox" checked><button id="discoverBtn">Find</button>',
    { url: 'http://localhost/' });
  global.window = dom.window;
  try {
    delete require.cache[require.resolve('../../electron/enhanced/ui.js')];
    const ui = require('../../electron/enhanced/ui.js');
    let clicks = 0;
    dom.window.document.getElementById('discoverBtn').addEventListener('click', () => { clicks++; });
    const timers = [];
    const setTimer = callback => timers.push(callback);
    const reset = () => {
      for (const id of ['autoDiscoverToggle']) delete dom.window.document.getElementById(id).dataset.wired;
    };
    assert.equal(ui.wireAutoDiscover({ setTimer }), false, 'first start');
    reset();
    assert.equal(ui.wireAutoDiscover({ setTimer }), true, 'second start');
    timers.shift()();
    assert.equal(clicks, 1);
    reset();
    const toggle = dom.window.document.getElementById('autoDiscoverToggle');
    toggle.checked = false; toggle.dispatchEvent(new dom.window.Event('change'));
    reset();
    assert.equal(ui.wireAutoDiscover({ setTimer }), false, 'turned off');
    assert.equal(toggle.checked, false);
  } finally {
    delete global.window;
  }
});

test('the Help search shows matching questions, hides empty groups and says when nothing matches', () => {
  const dom = new JSDOM(`<section id="helpPage"><input id="helpSearch" type="search"><p id="helpNoResult" hidden></p>
    <h3 class="help-group">Start</h3><details class="faq" open><summary>What do I need?</summary><p>A PS5.</p></details>
    <h3 class="help-group">Transfers</h3><details class="faq"><summary>Can I upload a PS4 save?</summary><p>Use CUSA.</p></details>
    <details class="faq"><summary>Which user?</summary><p>Refresh users.</p></details></section>`);
  global.window = dom.window;
  try {
    delete require.cache[require.resolve('../../electron/enhanced/ui.js')];
    const ui = require('../../electron/enhanced/ui.js');
    const { document } = dom.window;
    assert.equal(ui.wireHelpSearch(), true);
    const input = document.getElementById('helpSearch');
    const items = [...document.querySelectorAll('details')];
    const groups = [...document.querySelectorAll('.help-group')];
    input.value = 'cusa'; input.dispatchEvent(new dom.window.Event('input'));
    assert.deepEqual(items.map(item => item.hidden), [true, false, true]);
    assert.equal(items[1].open, true, 'a match opens');
    assert.deepEqual(groups.map(group => group.hidden), [true, false]);
    assert.equal(document.getElementById('helpNoResult').hidden, true);
    input.value = 'nothing here'; input.dispatchEvent(new dom.window.Event('input'));
    assert.equal(document.getElementById('helpNoResult').hidden, false);
    input.value = ''; input.dispatchEvent(new dom.window.Event('input'));
    assert.deepEqual(items.map(item => [item.hidden, item.open]), [[false, true], [false, false], [false, false]], 'back as it was');
  } finally {
    delete global.window;
  }
});

test('Report a problem sends what happened and leaves out the log when asked', async () => {
  const dom = new JSDOM(`<select id="reportArea"><option value="upload" selected>Upload</option></select>
    <textarea id="reportText">Stuck at MyPS5Name</textarea><input id="reportIncludeLog" type="checkbox">
    <input id="reportIncludeHistory" type="checkbox" checked><button id="bugReportBtn"></button><button id="bugSummaryBtn"></button>
    <p id="bugReportStatus"></p><div id="log"><div data-level="error">Upload failed at 192.168.1.20</div></div>`);
  global.window = dom.window;
  dom.window.GarlicPrivateText = require('../../electron/enhanced/private_text.js');
  dom.window.GarlicPrivateText.addNames(['MyPS5Name']);
  const copied = [];
  Object.defineProperty(dom.window.navigator, 'clipboard', { value: { writeText: async text => copied.push(text) } });
  try {
    delete require.cache[require.resolve('../../electron/enhanced/ui.js')];
    const ui = require('../../electron/enhanced/ui.js');
    const sent = [];
    ui.wireBugReport({ bugReport: async (log, details) => { sent.push([log, details]); return { name: 'r.zip', bytes: 10 }; },
      bugSummary: async details => `summary ${details.area}` });
    dom.window.document.getElementById('bugReportBtn').click();
    await new Promise(resolve => setTimeout(resolve, 0));
    assert.equal(sent[0][0], '', 'no log when unchecked');
    assert.deepEqual(sent[0][1], { area: 'upload', text: 'Stuck at [hidden]', includeLog: false, includeHistory: true,
      errors: ['Upload failed at [hidden]'], tester: false });
    dom.window.document.getElementById('bugSummaryBtn').click();
    await new Promise(resolve => setTimeout(resolve, 0));
    assert.deepEqual(copied, ['summary upload']);
    assert.match(dom.window.document.getElementById('bugReportStatus').textContent, /Summary copied/);
  } finally {
    delete global.window;
  }
});
