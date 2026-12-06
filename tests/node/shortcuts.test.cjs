// GarlicTransfer Enhanced: Ctrl/Cmd+F, F5 and Esc.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { JSDOM } = require('jsdom');

const html = `<section id="consolePage" class="page"><button id="discoverBtn">Find</button></section>
<section id="libraryPage" class="page" hidden><input id="mySavesSearch" type="search"><button id="refreshMySavesBtn">Refresh</button></section>
<section id="historyPage" class="page" hidden><input id="historySearch" type="search"></section>
<nav><button class="nav-item" data-page="history">History</button></nav>
<div id="logDock"><input id="logSearch" type="search"></div><dialog id="d"></dialog>`;

test('shortcuts search, refresh and close the log on the page shown', async () => {
  const dom = new JSDOM(html, { url: 'http://localhost/', pretendToBeVisual: true });
  const { window } = dom, { document } = window;
  if (document.readyState === 'loading') await new Promise(resolve => document.addEventListener('DOMContentLoaded', resolve, { once: true }));
  // jsdom has no layout: every element counts as shown unless hidden.
  window.Element.prototype.getClientRects = function () { return this.closest('[hidden]') ? [] : [{}]; };
  global.window = window; global.document = window.document;
  try {
    window.eval(fs.readFileSync(path.join(__dirname, '../../electron/enhanced/ui.js'), 'utf8'));
    const press = (key, extra = {}) => {
      const event = new window.KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...extra });
      document.dispatchEvent(event);
      return event;
    };
    const clicks = [];
    for (const id of ['discoverBtn', 'refreshMySavesBtn']) document.getElementById(id).addEventListener('click', () => clicks.push(id));
    document.querySelector('.nav-item').addEventListener('click', () => clicks.push('history'));
    assert.equal(press('F5').defaultPrevented, true);
    assert.deepEqual(clicks, ['discoverBtn']);
    press('f', { ctrlKey: true });
    assert.equal(document.activeElement.id, 'logSearch', 'no search on the Console page: the log search');
    assert.ok(document.getElementById('logDock').classList.contains('expanded'));
    press('Escape');
    assert.equal(document.getElementById('logDock').classList.contains('expanded'), false);
    document.getElementById('consolePage').hidden = true;
    document.getElementById('libraryPage').hidden = false;
    press('f', { metaKey: true });
    assert.equal(document.activeElement.id, 'mySavesSearch');
    press('F5');
    document.getElementById('libraryPage').hidden = true;
    document.getElementById('historyPage').hidden = false;
    press('F5');
    assert.deepEqual(clicks, ['discoverBtn', 'refreshMySavesBtn', 'history']);
    document.getElementById('d').setAttribute('open', '');
    assert.equal(press('F5').defaultPrevented, false, 'dialogs keep their own keys');
  } finally {
    delete global.window; delete global.document;
    dom.window.close();
  }
});
