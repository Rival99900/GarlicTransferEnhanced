// GarlicTransfer Enhanced: your own name and color for each PS5.
const test = require('node:test');
const assert = require('node:assert/strict');
const { JSDOM } = require('jsdom');
const labels = require('../../electron/enhanced/console_labels.js');
const { create } = require('../../electron/console_locator.js');

function memoryStorage() {
  const data = new Map();
  return { getItem: key => (data.has(key) ? data.get(key) : null), setItem: (key, value) => data.set(key, String(value)), data };
}

test('labels are kept per Console ID, cleaned and removable', () => {
  const storage = memoryStorage();
  assert.deepEqual(labels.set(storage, 'a1b2c3d4e5f6', { name: ' Salon\u0007 PS5 ', color: '#E5484D' }), { name: 'Salon PS5', color: '#e5484d' });
  labels.set(storage, 'F6E5D4C3B2A1', { name: 'x'.repeat(80), color: 'javascript:alert(1)' });
  assert.deepEqual(labels.load(storage), {
    A1B2C3D4E5F6: { name: 'Salon PS5', color: '#e5484d' },
    F6E5D4C3B2A1: { name: 'x'.repeat(40), color: '' },
  });
  assert.equal(labels.set(storage, 'A1B2C3D4E5F6', {}), null);
  assert.deepEqual(Object.keys(labels.load(storage)), ['F6E5D4C3B2A1']);
  assert.throws(() => labels.set(storage, '', { name: 'x' }), /Console ID/);
  storage.setItem(labels.KEY, '{not json');
  assert.deepEqual(labels.load(storage), {});
});

test('labelled consoles keep the PS5 name and show yours with its color', () => {
  const consoles = [{ host: '192.168.1.20', hostId: 'A1B2C3D4E5F6', name: 'PS5-1' }, { host: '192.168.1.42', hostId: 'F6E5D4C3B2A1', name: 'PS5-2' }];
  const labelled = labels.apply(consoles, { A1B2C3D4E5F6: { name: 'Salon', color: '#46a758' } });
  assert.deepEqual(labelled[0], { host: '192.168.1.20', hostId: 'A1B2C3D4E5F6', name: 'Salon', originalName: 'PS5-1', color: '#46a758' });
  assert.equal(labelled[1].name, 'PS5-2');
  const again = labels.apply(labelled, {});
  assert.equal(again[0].name, 'PS5-1', 'removing a label gives the PS5 name back');
  assert.equal(again[0].color, undefined);
});

test('the Console page shows the color and opens the label editor', t => {
  const dom = new JSDOM('<table><tbody id="rows"></tbody></table>');
  t.after(() => dom.window.close());
  const document = dom.window.document, tbody = document.getElementById('rows'), edited = [];
  const locator = create(document, tbody, { onLabel: console => edited.push(console.host) });
  locator.render([{ host: '192.168.1.20', type: 'PS5', firmware: '10.01', hostId: 'A1B2C3D4E5F6', name: 'Salon', originalName: 'PS5-1', color: '#46a758' },
    { host: '192.168.1.42', type: 'PS5', firmware: '07.61', name: 'No ID' }]);
  const [first, second] = tbody.querySelectorAll('.console-locator-name');
  assert.equal(first.querySelector('.console-name-text').textContent, 'Salon');
  assert.equal(first.style.getPropertyValue('--console-color'), '#46a758');
  assert.match(first.title, /PS5-1/);
  assert.equal(second.querySelector('.console-label-edit').hidden, true, 'no Console ID, nothing to key the label on');
  first.querySelector('.console-label-edit').click();
  assert.deepEqual(edited, ['192.168.1.20']);
});
