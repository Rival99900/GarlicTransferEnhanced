const test = require('node:test');
const assert = require('node:assert/strict');
const { JSDOM } = require('jsdom');

// GarlicTransfer Enhanced 0.5.0: search everywhere (Ctrl+K).
test('global search finds settings, help, history and PS5 entries', () => {
  const dom = new JSDOM(`<nav><button class="nav-item" data-page="settings"></button><button class="nav-item" data-page="library"></button></nav>
    <select id="consoleSelect"><option value="">Choose</option><option value="10.0.0.2">Living room PS5</option></select>
    <ol id="historyList"><li>Download · Elden Ring · 2 saves</li></ol>
    <section id="settingsPage"><details><summary>Advanced</summary><label>Wait for GarlicSaves up to<select id="w"></select></label></details><h3>Oracle</h3></section>
    <section id="helpPage"><details><summary>The PS5 is not found?</summary></details></section>
    <input id="mySavesSearch">`);
  global.window = dom.window;
  global.document = dom.window.document;
  global.Event = dom.window.Event;
  const search = require('../../electron/enhanced/global_search.js');
  const labels = query => search.search(query, dom.window.document).map(result => `${result.group}: ${result.label}`);
  assert.deepEqual(labels(''), []);
  assert.deepEqual(labels('garlicsaves wait'), ['Library: Search the Library for “garlicsaves wait”', 'Settings: Wait for GarlicSaves up to']);
  assert.ok(labels('elden').includes('History: Download · Elden Ring · 2 saves'));
  assert.ok(labels('living').includes('PS5: Living room PS5'));
  assert.ok(labels('not found').includes('Help: The PS5 is not found?'));

  let opened = '';
  dom.window.document.querySelector('[data-page="settings"]').addEventListener('click', () => { opened = 'settings'; });
  const result = search.search('wait', dom.window.document).find(item => item.group === 'Settings');
  result.open();
  assert.equal(opened, 'settings');
  assert.equal(dom.window.document.querySelector('#settingsPage details').open, true);

  search.search('zelda', dom.window.document)[0].open();
  assert.equal(dom.window.document.getElementById('mySavesSearch').value, 'zelda');
  delete global.window; delete global.document; delete global.Event;
});
