// GarlicTransfer Enhanced 0.5.0: a code, a title and steps for known errors.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { classify, line, RULES } = require('../../dist/ui/enhanced/error_catalog.js');

const code = message => classify(message)?.code || null;

test('real backend and main messages get the right code', () => {
  assert.equal(code('Pairing stopped (EOFError): connection closed after 0/40 bytes'), 'GTE-PS5-02');
  assert.equal(code('[Errno 111] Connection refused'), 'GTE-NET-02');
  assert.equal(code('data port 1005 refused on fe80::1%12'), 'GTE-NET-02');
  assert.equal(code('timed out'), 'GTE-NET-03');
  assert.equal(code('hardware-3 transfers need IPv6 on the adapter used by this connection; enable IPv6 and retry'), 'GTE-NET-04');
  assert.equal(code('[WinError 10048] Only one usage of each socket address is normally permitted'), 'GTE-NET-05');
  assert.equal(code('Selected console identity changed; discover the PS5 again.'), 'GTE-PS5-01');
  assert.equal(code('entry 42 request failed: 0x80020019'), 'GTE-PS5-03');
  assert.equal(code('RuntimeError: client rejected Data Transfer with result 0x6. The PS5 refused without asking for the power button.'), 'GTE-PS5-06');
  assert.equal(code('client rejected Data Transfer with result 0x60.'), 'GTE-PS5-03');
  assert.equal(code('connection closed after 12/24 bytes'), 'GTE-PS5-04');
  assert.equal(code("The download contains an unsupported encrypted save filename: 'bad?name' (PPSA01234)."), 'GTE-SAVE-01');
  assert.equal(code('The save download is incomplete.'), 'GTE-SAVE-04');
  assert.equal(code('Save library root cannot be a symbolic link.'), 'GTE-LIB-03');
  assert.equal(code('[Errno 28] No space left on device'), 'GTE-LIB-02');
  assert.equal(code('key oracle closed the connection without keys (0/40 bytes)'), 'GTE-GS-01');
  assert.equal(code('HTTP 401 Missing X-Worker-Key header'), 'GTE-GS-02');
  assert.equal(code('No volunteer worker finished the derivation'), 'GTE-GS-03');
  // 0.5.1: the suspended free queue, also when it reaches Python as 0/40 bytes or comes back from a save job.
  const rust = require('node:fs').readFileSync(require('node:path').join(__dirname, '../../src-tauri/core/src/garlic.rs'), 'utf8');
  const [SUSPENDED, DAILY_LIMIT] = ['SUSPENDED', 'DAILY_LIMIT'].map(name => new RegExp(`${name}: &str = "((?:[^"\\\\]|\\\\[^])+)"`).exec(rust)[1].replace(/\\\n\s*/g, ''));
  assert.equal(code(SUSPENDED), 'GTE-GS-05');
  assert.equal(code(`GarlicSaves: ${SUSPENDED} (key oracle closed the connection without keys (0/40 bytes))`), 'GTE-GS-05');
  assert.equal(code('GarlicSaves returned HTTP 403: The free queue is suspended until further notice.'), 'GTE-GS-05');
  assert.equal(code('GarlicSaves: GarlicSaves did not take the job within 30 minutes (Free submissions are closed). Try again later'), 'GTE-GS-04');
  // 15/12/2026: the free queue is back, 50 jobs a day per user.
  assert.equal(code(DAILY_LIMIT), 'GTE-GS-06');
  assert.equal(code('GarlicSaves returned HTTP 429: Daily limit reached (50 jobs per day).'), 'GTE-GS-06');
  assert.equal(code('GarlicSaves does not take sdimg_playline0: it is 507 MB, and its limit is 64 MB per file for now. Nothing was changed. Your own jailbroken PS5 has no such limit (Settings → Oracle).'), 'GTE-GS-07');
  assert.equal(code("ModuleNotFoundError: No module named 'cryptography'"), 'GTE-APP-02');
  assert.equal(code('unexpected GUR5 record: 3 bytes'), 'GTE-APP-01');
  assert.equal(code('Select at least one completed save to upload.'), null, 'already says what to do: no code');
  assert.equal(code(''), null);
});

test('codes are unique, every rule has a title and steps, and the texts are collected for translation', () => {
  const codes = RULES.map(rule => rule.code);
  assert.equal(new Set(codes).size, codes.length);
  for (const rule of RULES) {
    assert.match(rule.code, /^GTE-(NET|PS5|SAVE|LIB|GS|APP)-\d\d$/);
    assert.ok(rule.title && rule.steps.length, rule.code);
  }
  const source = JSON.parse(fs.readFileSync(path.join(__dirname, '../../src/locales/source.json'), 'utf8'));
  const texts = new Set(Array.isArray(source) ? source : Object.keys(source));
  for (const rule of RULES) for (const text of [rule.title, ...rule.steps]) assert.ok(texts.has(text), `not in source.json: ${text}`);
});

test('the log line is translated piece by piece', () => {
  const entry = classify('timed out');
  assert.equal(line(entry, text => text), `The PS5 did not answer in time. What to do: ${entry.steps.join(' ')}`);
  assert.doesNotMatch(line(entry), /GTE-/, 'the internal code is never shown');
  assert.match(line(entry, text => `«${text}»`), /^«The PS5 did not answer in time»\. «What to do:» «/);
  assert.equal(line(null), '');
});

test('the renderer adds the line only when no PS5 code window explains the error', () => {
  const renderer = fs.readFileSync(path.join(__dirname, '../../dist/ui/renderer.js'), 'utf8');
  assert.match(renderer, /const known = ps5Error \? null : window\.GarlicErrorCatalog\?\.classify\(event\.message\);/);
});

test('Help explains a PS5 code typed by hand: NW-102264 in detail, any other in general', () => {
  const { JSDOM } = require('jsdom');
  const html = fs.readFileSync(path.join(__dirname, '../../dist/ui/index.html'), 'utf8');
  const card = html.match(/<div id="ps5CodeCard"[\s\S]*?<\/div>\s*<p id="ps5CodeStatus"[^>]*><\/p>\s*<\/div>/)[0];
  const dom = new JSDOM(card);
  global.window = dom.window; global.document = dom.window.document;
  try {
    delete require.cache[require.resolve('../../dist/ui/enhanced/ui.js')];
    const ui = require('../../dist/ui/enhanced/ui.js');
    const errors = require('../../dist/ui/enhanced/ps5_errors.js');
    const shown = [];
    assert.equal(ui.wirePs5Code({ ...errors, show: error => { shown.push(error.code); return Promise.resolve(true); } }), true);
    const input = dom.window.document.getElementById('ps5CodeInput');
    input.value = ' nw-102264-3 ';
    dom.window.document.getElementById('ps5CodeBtn').click();
    input.value = 'CE-112036-3';
    dom.window.document.getElementById('ps5CodeBtn').click();
    input.value = 'hello';
    dom.window.document.getElementById('ps5CodeBtn').click();
    assert.deepEqual(shown, ['NW-102264-3', 'CE-112036-3'], 'the code as typed, for the GarlicSaves lookup');
    assert.match(dom.window.document.getElementById('ps5CodeStatus').textContent, /Type the code as the PS5 shows it/);
  } finally {
    delete global.window; delete global.document;
  }
});
