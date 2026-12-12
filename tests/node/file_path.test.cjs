// GarlicTransfer Enhanced 0.5.0: dropped files keep a local path under Electron 32+.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { JSDOM } = require('jsdom');

test('a dropped file without .path gets the one webUtils gives', () => {
  const dom = new JSDOM('<div id="zone"></div>', { runScripts: 'outside-only' });
  const { window } = dom;
  window.garlicEnhanced = { pathForFile: file => (file.name === 'save.zip' ? 'C:\\\\Saves\\\\save.zip' : '') };
  window.eval(fs.readFileSync(path.join(__dirname, '../../electron/enhanced/file_path.js'), 'utf8'));
  const file = new window.File(['x'], 'save.zip');
  const other = new window.File(['x'], 'unknown.bin');
  const files = [file, other];
  const event = new window.Event('drop', { bubbles: true });
  Object.defineProperty(event, 'dataTransfer', { value: { files } });
  let seen = null;
  window.document.getElementById('zone').addEventListener('drop', () => { seen = files.map(item => item.path); });
  window.document.getElementById('zone').dispatchEvent(event);
  assert.deepEqual(seen, ['C:\\\\Saves\\\\save.zip', undefined]);
});

test('the page loads the helper before the drop zones, and the preload uses webUtils', () => {
  const html = fs.readFileSync(path.join(__dirname, '../../electron/index.html'), 'utf8');
  assert.ok(html.indexOf('enhanced/file_path.js') < html.indexOf('renderer.js'));
  assert.match(fs.readFileSync(path.join(__dirname, '../../electron/preload.cjs'), 'utf8'), /webUtils\.getPathForFile\(file\)/);
});
