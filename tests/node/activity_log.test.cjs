const test = require('node:test');
const assert = require('node:assert/strict');
const { JSDOM } = require('jsdom');
const log = require('../../electron/enhanced/activity_log.js');

test('common backend lines become plain sentences with a level', () => {
  const cases = [
    ['[error] RuntimeError: client rejected Data Transfer with result 0x11. Stored pairing may be for a different PSN user; pair this PS5 again.', 'error', /PSN account does not match/],
    ['[error] EOFError: connection closed after 0/24 bytes', 'error', /closed the connection/],
    ['[error] EOFError: key oracle closed the connection without keys (0/40 bytes)', 'error', /key oracle closed the connection without sending keys.*GarlicWorker.*Use remote oracle/],
    ['[oracle] Queue position 3 of 9', 'info', /position 3 of 9/],
    ['[oracle] GarlicSaves job status: HTTP 502, retrying in 1 s (1/4)', 'warning', /busy \(HTTP 502\)/],
    ['[worker] PPR derivation complete', 'success', /Keys received/],
    ['[oracle] HTOS returned a non-JSON response (500): 500 Internal Server Error', 'error', /error 500/],
    ['[pairing] The PS5 refused the saved pairing. It has been forgotten.', 'warning', /pair the PS5 again/],
    ['[enhanced] Imported settings from GarlicTransfer.', 'success', /Settings imported from GarlicTransfer/],
    ['[oracle] using volunteer workers through https://garlicsaves.com', 'info', /^Keys come from GarlicSaves volunteer workers\.$/],
    ['[library] Copied 120 files from GarlicTransfer…', 'progress', /120 files/],
    ['[error] ValueError: auto-resign failed', 'error', /^auto-resign failed$/],
  ];
  for (const [line, level, text] of cases) {
    const result = log.describe(line);
    assert.equal(result.level, level, line);
    assert.match(result.text, text, line);
    assert.equal(result.technical, false, line);
  }
});

test('protocol lines are technical details', () => {
  for (const line of [
    '[data] cmd=0xb5 sub=30 version=0x140 body=24',
    '[cmd] response complete cmd=0x93',
    'Encrypted channel: 192.168.1.20',
    'Protocol version: 0x140; body firmware: 0x14220000',
    '[ddp] listening on UDP 1006',
    '3e62ba13c008000001000000000000000300000000000000',
    '[oracle] deriving keys via 127.0.0.1:50263',
    '[oracle] using 192.168.1.20:9022',
    '[pairing] cached console approval for future metadata downloads',
  ]) assert.equal(log.describe(line).technical, true, line);
});

test('entries keep the raw line for copying and hide technical rows by level', () => {
  const dom = new JSDOM('<div id="log"></div>');
  const container = dom.window.document.getElementById('log');
  log.append(container, '[data] cmd=0xb5 sub=30');
  log.append(container, '[error] EOFError: connection closed after 0/24 bytes');
  const rows = [...container.children];
  assert.equal(rows.length, 2);
  assert.equal(rows[0].dataset.technical, '1');
  assert.equal(rows[1].dataset.level, 'error');
  assert.equal(rows[1].querySelector('.log-original').textContent, '[error] EOFError: connection closed after 0/24 bytes');
  const raw = log.rawText(container);
  assert.match(raw, /\d\d:\d\d:\d\d \[data\] cmd=0xb5 sub=30/);
  assert.match(raw, /\[error\] EOFError: connection closed after 0\/24 bytes/);
});

test('multi-line messages become one entry per line and the log stays bounded', () => {
  const dom = new JSDOM('<div id="log"></div>');
  const container = dom.window.document.getElementById('log');
  log.append(container, 'first\nsecond\n');
  assert.equal(container.children.length, 2);
  for (let index = 0; index < 2100; index++) log.append(container, `line ${index}`);
  assert.equal(container.children.length, 2000);
  assert.equal(container.lastElementChild.dataset.raw, 'line 2099');
});

test('progress rows update in place without the [progress] tag on screen', () => {
  const dom = new JSDOM('<div id="log"></div>');
  const container = dom.window.document.getElementById('log');
  const { node, row } = log.progressNode(container);
  node.data = '[progress] save.bin: 1 / 2 bytes (50.0%) · Estimating time…\n';
  assert.equal(row.querySelector('.log-text').textContent, 'save.bin: 1 / 2 bytes (50.0%) · Estimating time…');
  assert.equal(node.data, '[progress] save.bin: 1 / 2 bytes (50.0%) · Estimating time…\n');
  assert.equal(row.dataset.raw, '[progress] save.bin: 1 / 2 bytes (50.0%) · Estimating time…');
  assert.equal(row.dataset.level, 'progress');
});

test('listeners hear every new entry', () => {
  const dom = new JSDOM('<div id="log"></div>');
  const container = dom.window.document.getElementById('log');
  const seen = [];
  const stop = log.subscribe((_container, row) => seen.push(row.dataset.level));
  log.append(container, '[error] failed');
  stop();
  log.append(container, 'ignored');
  assert.deepEqual(seen, ['error']);
});

test('blank backend lines add no empty row', () => {
  const dom = new JSDOM('<div id="log"></div>');
  const container = dom.window.document.getElementById('log');
  for (const blank of ['', '\r', '  \n', '\r\n']) assert.equal(log.append(container, blank), null, JSON.stringify(blank));
  assert.equal(container.childElementCount, 0);
});

test('paths, addresses and IDs in a line go into their own private spans', () => {
  const dom = new JSDOM('<div id="log"></div>');
  dom.window.GarlicPrivateText = require('../../electron/enhanced/private_text.js');
  globalThis.GarlicPrivateText = dom.window.GarlicPrivateText;
  try {
    const container = dom.window.document.getElementById('log');
    const row = log.append(container, 'Downloaded 2 selected entries to C:\\Users\\Player\\Saves');
    const text = row.querySelector('.log-text');
    assert.match(text.textContent, /Downloaded 2 selected entries to C:\\Users/);
    const hidden = [...text.querySelectorAll('[data-youtube-private]')].map(span => span.textContent);
    assert.deepEqual(hidden, ['C:\\Users\\Player\\Saves']);
  } finally {
    delete globalThis.GarlicPrivateText;
  }
});

test('sections group transfers; filters and search hide the other rows', () => {
  const { document } = new JSDOM('<div id="log"></div>').window;
  const container = document.getElementById('log');
  log.section(container, { raw: 'Download: listing the saves on the PS5', text: 'Download: listing the saves on the PS5' });
  log.appendStep(container, { raw: 'Save list received.', text: 'Save list received.', level: 'success' });
  log.append(container, '[oracle] GarlicSaves job status: HTTP 502, retrying in 1 s (1/4)');
  log.append(container, '[error] EOFError: connection closed after 0/24 bytes');
  log.append(container, 'Connecting to 192.168.1.20');
  log.section(container, { raw: 'Upload: sending saves to the PS5', text: 'Upload: sending saves to the PS5' });
  const shown = () => [...container.children].filter(row => !row.classList.contains('log-filtered')).map(row => row.dataset.level);
  assert.match(log.rawText(container), /\[section\] Upload: sending saves/);
  log.applyView(container, { filter: 'all' });
  assert.deepEqual(shown(), ['section', 'success', 'warning', 'error', 'info', 'section']);
  log.applyView(container, { filter: 'steps' });
  assert.deepEqual(shown(), ['section', 'success', 'warning', 'error', 'section']);
  log.applyView(container, { filter: 'problems' });
  assert.deepEqual(shown(), ['section', 'warning', 'error', 'section']);
  log.applyView(container, { filter: 'errors' });
  assert.deepEqual(shown(), ['section', 'error', 'section']);
  log.applyView(container, { filter: 'all', query: 'busy' });
  assert.deepEqual(shown(), ['warning'], 'search hides headings that do not match');
  log.applyView(container, { filter: 'all', query: 'EOFError' });
  assert.deepEqual(shown(), ['error'], 'search also reads the raw line');
});

test('a step written as technical stays under "Show technical details"', () => {
  const { document } = new JSDOM('<div id="log"></div>').window;
  const container = document.getElementById('log');
  const shown = log.appendStep(container, { raw: 'PS5 192.0.2.10 not found.', text: 'The PS5 is not answering.', level: 'warning' });
  const repeat = log.appendStep(container, { raw: 'PS5 192.0.2.10 found again.', text: 'The PS5 is back.', level: 'success', technical: true });
  assert.equal(shown.dataset.technical, undefined);
  assert.equal(repeat.dataset.technical, '1');
  assert.match(log.rawText(container), /found again/);
});

// 0.5.2: one visible line per error (the 0/40 bytes error showed two or three times).
test('the same error shows once: the copy and the plain line under a code go to technical details', () => {
  const dom = new JSDOM('<div id="log"></div>');
  const box = dom.window.document.getElementById('log');
  const message = 'key oracle closed the connection without keys (0/40 bytes)';
  log.append(box, `[cmd] session ended: ${message}`);
  log.append(box, `[error] ${message}`);
  const visible = () => [...box.children].filter(row => !row.dataset.technical);
  assert.equal(visible().length, 1, 'the error event repeats the backend line');
  assert.equal(box.children.length, 2, 'both stay for Copy');
  log.appendStep(box, { raw: `[GTE-GS-01] ${message}`, text: 'GTE-GS-01 GarlicSaves gave no keys', level: 'error' });
  const reason = log.describe(`[error] ${message}`).text;
  assert.equal(log.quietDuplicates(box, reason), 1);
  assert.deepEqual(visible().map(row => row.querySelector('.log-text').textContent), ['GTE-GS-01 GarlicSaves gave no keys']);
  log.append(box, '[error] another problem');
  assert.equal(visible().length, 2, 'a different error still shows');
});
