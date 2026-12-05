const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { JSDOM } = require('jsdom');

const html = fs.readFileSync(path.join(__dirname, '../../electron/index.html'), 'utf8');
const script = fs.readFileSync(path.join(__dirname, '../../electron/enhanced/guide.js'), 'utf8');

async function page() {
  // Only the markup: the guide must work on the static page.
  const dom = new JSDOM(html.replace(/<script[^>]*><\/script>/g, ''), { runScripts: 'outside-only', url: 'file:///index.html' });
  const { window } = dom;
  const shown = [];
  window.showPage = name => shown.push(name);
  window.HTMLDialogElement.prototype.showModal = function () { this.setAttribute('open', ''); };
  window.HTMLDialogElement.prototype.close = function () { this.removeAttribute('open'); };
  window.eval(script);
  if (window.document.readyState === 'loading') {
    await new Promise(resolve => window.document.addEventListener('DOMContentLoaded', resolve, { once: true }));
  }
  return { dom, window, document: window.document, shown };
}

test('the getting started steps follow the console and settings controls', async t => {
  const { window, document } = await page();
  t.after(() => window.close());
  const state = () => [...document.querySelectorAll('#startGuide [data-step]')].map(step => step.dataset.state);
  assert.deepEqual(state(), ['todo', 'todo', 'todo', 'todo']);
  document.getElementById('workerKey').value = 'key';
  document.getElementById('useRemoteOracle').checked = true;
  const select = document.getElementById('consoleSelect');
  select.add(new window.Option('PS5', '192.0.2.4'));
  select.value = '192.0.2.4';
  // The pairing cell of the chosen PS5 in the console list (upstream #71).
  document.getElementById('consoleLocatorRows').insertAdjacentHTML('beforeend',
    '<tr class="console-locator-row"><td><span class="console-locator-pairing paired" data-pairing="paired"><button class="console-pair-button" data-host="192.0.2.4">Paired</button></span></td></tr>');
  window.GarlicGuide.refresh();
  assert.deepEqual(state(), ['done', 'done', 'done', 'todo']);
  assert.equal(document.querySelector('#startGuide .next-step').dataset.step, 'transfer');
  assert.equal(document.getElementById('downloadNoConsole').hidden, true);
});

test('the replace assistant unlocks each step after the previous one', async t => {
  const { window, document, shown } = await page();
  t.after(() => window.close());
  const dialog = document.getElementById('replaceAssistant');
  document.getElementById('openReplaceAssistantBtn').click();
  assert.equal(dialog.hasAttribute('open'), true);
  const steps = () => [...dialog.querySelectorAll('[data-replace-step]')].map(step => step.dataset.state);
  assert.deepEqual(steps(), ['current', 'locked', 'locked']);
  assert.equal(dialog.querySelector('[data-replace-action="upload"]').disabled, true);
  const tick = name => {
    const box = dialog.querySelector(`[data-replace-check="${name}"]`);
    box.checked = true;
    box.dispatchEvent(new window.Event('change'));
  };
  tick('backup');
  assert.deepEqual(steps(), ['done', 'current', 'locked']);
  tick('delete');
  assert.deepEqual(steps(), ['done', 'done', 'current']);
  dialog.querySelector('[data-replace-action="upload"]').click();
  assert.equal(dialog.hasAttribute('open'), false);
  assert.deepEqual(shown, ['upload']);
});

test('guide buttons go to the right page and the start guide can be hidden and shown', async t => {
  const { window, document, shown } = await page();
  t.after(() => window.close());
  document.querySelector('#startGuide [data-guide-action="download"]').click();
  document.getElementById('startGuideHide').click();
  assert.equal(document.getElementById('startGuide').hidden, true);
  document.querySelector('[data-guide-action="show-start"]').click();
  assert.equal(document.getElementById('startGuide').hidden, false);
  assert.deepEqual(shown, ['download', 'console']);
});
