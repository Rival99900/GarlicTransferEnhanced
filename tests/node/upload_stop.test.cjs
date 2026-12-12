// GarlicTransfer Enhanced 0.5.0: the upload watchdog stops after 3, 6 or 10
// minutes of silence, or never (Settings → Advanced connection settings).
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { JSDOM } = require('jsdom');
const { createUploadWatch, uploadStopMs, WARN_MS, STOP_MS } = require('../../electron/enhanced/upload_watch.cjs');

const root = path.resolve(__dirname, '../..');

test('the stop delay follows the choice, and never means only the warning', () => {
  assert.equal(uploadStopMs(3), 3 * 60000);
  assert.equal(uploadStopMs('10'), 10 * 60000);
  assert.equal(uploadStopMs(0), Infinity);
  for (const odd of [undefined, null, 'x', 7, -1]) assert.equal(uploadStopMs(odd), STOP_MS, String(odd));
  let now = 0, timer = null;
  const events = [];
  const watch = createUploadWatch({ now: () => now, setTimer: fn => { timer = fn; return 1; }, clearTimer: () => { timer = null; },
    onWarn: () => events.push('warn'), onStop: () => events.push('stop'), stopMs: uploadStopMs(0) });
  watch.start();
  now += WARN_MS + 1000; timer();
  now += 24 * 60 * 60000; timer();
  assert.deepEqual(events, ['warn'], 'a whole day of silence: warned once, never stopped');
  assert.equal(watch.running(), true);
});

test('the setting is a select kept per computer, 6 minutes by default', () => {
  const html = fs.readFileSync(path.join(root, 'electron/index.html'), 'utf8');
  const select = html.match(/<select id="uploadStopAfter">[\s\S]*?<\/select>/)[0];
  const dom = new JSDOM(`<body>${select}</body>`);
  const store = new Map();
  const storage = { getItem: key => (store.has(key) ? store.get(key) : null), setItem: (key, value) => store.set(key, String(value)) };
  global.window = dom.window;
  global.document = dom.window.document;
  try {
    delete require.cache[require.resolve('../../electron/enhanced/ui.js')];
    const ui = require('../../electron/enhanced/ui.js');
    assert.equal(ui.uploadStopMinutes(storage), 6);
    assert.equal(ui.wireUploadStop(storage), true);
    const node = dom.window.document.getElementById('uploadStopAfter');
    assert.equal(node.value, '6');
    node.value = '0';
    node.dispatchEvent(new dom.window.Event('change'));
    assert.equal(ui.uploadStopMinutes(storage), 0);
    store.set('gte.uploadStopMinutes', '42');
    assert.equal(ui.uploadStopMinutes(storage), 6, 'an unknown value falls back to 6');
    assert.equal(ui.uploadStopMinutes({ getItem: () => { throw new Error('blocked'); } }), 6);
  } finally {
    delete global.window;
    delete global.document;
  }
});

test('the upload options carry the choice to the main process', () => {
  assert.match(fs.readFileSync(path.join(root, 'electron/renderer.js'), 'utf8'), /uploadStopMinutes: window\.GarlicEnhancedUi\?\.uploadStopMinutes\?\.\(\) \?\? 6/);
  assert.match(fs.readFileSync(path.join(root, 'electron/main.cjs'), 'utf8'), /stopMs: uploadStopMs\(options\.uploadStopMinutes\)/);
});
