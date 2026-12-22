// Save Editor (0.6.0): the page logic.
const test = require('node:test');
const assert = require('node:assert/strict');
const page = require('../../dist/ui/enhanced/save_editor_page.js');
const items = require('../../dist/ui/enhanced/save_editor_items.js');

test('the page sends only what changed', () => {
  const character = {
    id: 'userdata0001',
    fields: [{ key: 'Name', value: 'Tester', editable: true }, { key: 'Vigor', value: 10, editable: true }, { key: 'Level', value: 37, editable: false }],
    inventory: [{ ref: '7724', quantity: 5, editable: true }, { ref: '7740', quantity: 1, editable: false }],
  };
  assert.equal(page.hasChanges(page.collectChanges(character, { fields: { Vigor: '10' }, quantities: { 7724: '5' }, add: [] })), false);
  assert.deepEqual(page.collectChanges(character, { fields: { Vigor: '30', Level: '99' }, quantities: { 7724: '42', 7740: '9' }, add: [] }),
    { character: 'userdata0001', fields: { Vigor: 30 }, quantities: { 7724: 42 } });
});

test('Library saves are matched by their title ID, or by name when not every ID is known', () => {
  const saves = [{ titleId: 'CUSA18723' }, { titleId: 'ppsa04608' }, { titleId: 'CUSA00001', title: 'Lies of P Deluxe' }, { titleId: 'CUSA00002' }];
  assert.equal(page.matchingSaves(saves, { titleIds: ['CUSA18723', 'PPSA04608'] }).length, 2);
  assert.deepEqual(page.matchingSaves(saves, { titleIds: ['CUSA36848'], titleName: 'Lies of P' }), [saves[2]]);
});

test('levels, infusions, removals, effects and panels are sent only when they change', () => {
  const character = {
    id: '0', fields: [],
    inventory: [
      { ref: 'a', quantity: 1, level: 0, infusion: 0, removable: true },
      { ref: 'b', quantity: 1, level: 5, infusion: 2, removable: true },
      { ref: 'c', quantity: 1, effects: [{ key: 'effect1', value: 7, pool: '110' }] }],
    panels: [{ id: 'bonfires', entries: [{ key: '2650', value: 1 }, { key: '4650', value: 0 }] }],
  };
  const form = { ...items.emptyForm(), levels: { a: '10', b: '5' }, infusions: { a: 3, b: 4 }, remove: { b: true },
    effects: { c: { effect1: 9 } }, panels: { bonfires: { 2650: '1', 4650: '10' } } };
  assert.deepEqual(page.collectChanges(character, form), {
    character: '0', levels: { a: 10 }, infusions: { a: 3 }, effects: { c: { effect1: 9 } }, panels: { bonfires: { 4650: 10 } }, remove: ['b'] });
});

function dom() {
  const { JSDOM } = require('jsdom');
  return new JSDOM('<main></main>').window.document;
}

test('the item picker filters its own list and works with the keyboard', () => {
  const document = dom();
  const { Event, KeyboardEvent } = document.defaultView;
  const picked = [];
  const list = Array.from({ length: 500 }, (_, index) => ({ id: index, name: `Sword ${index}` }));
  const picker = items.createPicker(document, { items: list, onPick: item => picked.push(item.id) });
  document.body.append(picker.box);
  assert.equal(document.querySelector('datalist'), null);
  picker.input.dispatchEvent(new Event('focus'));
  assert.equal(picker.list.hidden, false);
  assert.match(picker.list.lastChild.textContent, /300 more/);
  picker.input.value = '42 swo';
  picker.input.dispatchEvent(new Event('input'));
  assert.deepEqual([...picker.list.children].map(row => row.textContent), ['Sword 42', 'Sword 142', 'Sword 242', 'Sword 342', 'Sword 420', 'Sword 421', 'Sword 422', 'Sword 423', 'Sword 424', 'Sword 425', 'Sword 426', 'Sword 427', 'Sword 428', 'Sword 429', 'Sword 442']);
  picker.input.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown' }));
  picker.input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter' }));
  assert.deepEqual(picked, [142]);
  assert.equal(picker.input.value, 'Sword 142');
  assert.equal(picker.list.hidden, true);
});

test('a whole category is added with one quantity, levels stop at the highest of each item', async () => {
  const document = dom();
  const form = items.emptyForm();
  const view = { addCategory: '', addQuantity: 1, addCopies: 1, addLevel: 0, addInfusion: 0 };
  const character = { canAdd: ['Goods', 'Weapons'], separateCopies: ['Weapons'], infusions: ['None', 'Fire'] };
  const catalog = { Goods: [{ id: 1, name: 'Soul' }, { id: 2, name: 'Herb' }], Weapons: [{ id: 3, name: 'Club', levelMax: 5, infusable: true }, { id: 4, name: 'Bow', levelMax: 10 }] };
  const box = items.addView(document, { character, form, view, loadCatalog: async () => catalog });
  document.body.append(box);
  await new Promise(resolve => setImmediate(resolve));
  const type = (label, value) => {
    const input = box.querySelector(`input[aria-label="${label}"]`);
    input.value = value;
    input.dispatchEvent(new document.defaultView.Event('input'));
  };
  type('Quantity', '999');
  box.querySelector('[data-action="add-all"]').click();
  assert.deepEqual(form.add.map(item => [item.id, item.quantity]), [[1, 999], [2, 999]]);
  const category = box.querySelector('select[aria-label="Category"]');
  category.value = 'Weapons';
  category.dispatchEvent(new document.defaultView.Event('change'));
  await new Promise(resolve => setImmediate(resolve));
  type('Upgrade', '10');
  box.querySelector('[data-action="add-all"]').click();
  assert.deepEqual(form.add.slice(2).map(item => [item.name, item.copies, item.level]), [['Club', 1, 5], ['Bow', 1, 10]]);
});

test('the inventory edits every listed item at once and a panel its ticks', () => {
  const document = dom();
  const form = items.emptyForm();
  const list = [{ ref: '1', name: 'Soul', category: 'Goods', quantity: 2, max: 9999, editable: true },
    { ref: '2', name: 'Club', category: 'Weapons', quantity: 1, max: 1, level: 0, levelMax: 5, infusion: 0, removable: true }];
  const view = { filter: '', category: items.ALL, bulkQuantity: 999, open: new Set(['bosses']) };
  const box = items.inventoryView(document, { character: { inventory: list, infusions: ['None', 'Fire'] }, data: {}, form, view });
  const press = text => [...box.querySelectorAll('button')].find(button => button.textContent.startsWith(text)).click();
  press('Set the quantity');
  press('Highest upgrade');
  press('Remove');
  assert.deepEqual([form.quantities, form.levels, form.remove], [{ 1: '999' }, { 2: '5' }, { 2: true }]);
  assert.ok(box.querySelector('tr.se-removed'));
  const panel = { id: 'bosses', title: 'Bosses', entries: [{ key: 'a', label: 'A', value: 1, toggle: true }, { key: 'b', label: 'B', value: 0, toggle: true }] };
  const details = items.panelView(document, { panel, form, view });
  assert.match(details.querySelector('summary').textContent, /1 \/ 2/);
  [...details.querySelectorAll('button')].find(button => button.textContent === 'Tick all listed').click();
  assert.deepEqual(form.panels.bosses, { a: 1, b: 1 });
  assert.match(details.querySelector('summary').textContent, /2 \/ 2/);
});
