// The Pals page of Palworld: what it shows, and what it asks the editor to change.
const test = require('node:test');
const assert = require('node:assert/strict');
const { JSDOM } = require('jsdom');
const pals = require('../../dist/ui/enhanced/save_editor_pals.js');
const page = require('../../dist/ui/enhanced/save_editor_page.js');
const items = require('../../dist/ui/enhanced/save_editor_items.js');
const table = require('../../src-tauri/core/data/save-editors/palworld-pals.json');

const data = () => ({ creatures: { ...table, highest: 80, trust: 200000 } });
const pal = (id, more = {}) => ({ id, box: 'palbox', slot: 0, kind: 'JetDragon', name: 'Jetragon', nick: '', level: 55, gender: 1, alpha: 0, lucky: 0, awake: 0, stars: 4, talents: [30, 62, 100], souls: [0, 0, 0, 0], trust: 3000,
  skills: ['FireBall'], learned: [], passives: ['Legend'], work: Array(13).fill(0), health: 4886, food: 100, calm: 100, ill: false, ...more });
const character = list => ({ id: 'player', name: 'Hunter', file: 'player', fields: [], inventory: [], panels: [], creatures: { boxes: [{ id: 'party', name: 'Party', slots: 5 }, { id: 'palbox', name: 'Palbox', slots: 960 }], list } });

function open(list) {
  const { document, Event, MouseEvent } = new JSDOM('<body></body>').window;
  const one = character(list);
  const form = items.emptyForm();
  const ctx = { character: one, data: data(), form, view: items.viewState(), act: (_, change) => { change(form); view.redraw(); }, typed: (_, change) => change(form) };
  const view = pals.palsView(document, ctx);
  document.body.append(view);
  const press = (text, root = view) => { const node = [...root.querySelectorAll('button')].find(button => button.textContent === text); assert.ok(node, text); node.click(); };
  return { document, form, view, press, one, Event, MouseEvent, changes: () => page.collectChanges(one, form, ctx.data) };
}

test('the numbers of a Pal are the ones of the game', () => {
  // Read in a real save: 5,066 of health for this Jetragon.
  assert.equal(pals.stats(data(), pal('a'))[0], 5066);
  assert.deepEqual([0, 5999, 6000, 200000].map(pals.heartsOf), [0, 0, 1, 10]);
  assert.ok(pals.stats(data(), pal('a', { lucky: 1 }))[0] > pals.stats(data(), pal('a'))[0]);
  assert.equal(pals.stats(data(), pal('a', { kind: 'Hunter_Bat' })), null);
});

test('every skill of the ready models is in the tables', () => {
  const known = new Set(table.passives.map(row => row[0]));
  for (const work of [false, true]) for (const id of pals.perfect(data(), work).passives) assert.ok(known.has(id), id);
});

test('one Pal is changed by its card, and only what differs is kept', () => {
  const { view, press, form, document, Event, changes, one } = open([pal('w1'), pal('w2', { nick: 'Drake', name: 'Jetragon' })]);
  assert.equal(view.querySelectorAll('.se-pal').length, 2);
  press('Alpha');
  const talent = view.querySelector('[name="talent-0"]');
  talent.value = '99'; talent.dispatchEvent(new Event('input'));
  const nick = view.querySelector('[name="nick"]');
  nick.value = 'Sky'; nick.dispatchEvent(new Event('input'));
  assert.deepEqual(changes().creatures, { w1: { alpha: 1, talents: [99, 62, 100], nick: 'Sky' } });
  assert.match(view.querySelector('[data-pal="w1"] strong').textContent, /Sky/);
  // Back to what the save holds: nothing to write.
  press('Alpha');
  nick.value = ''; nick.dispatchEvent(new Event('input'));
  const again = view.querySelector('[name="talent-0"]');
  again.value = '30'; again.dispatchEvent(new Event('input'));
  assert.equal(changes().creatures, undefined);
  view.querySelector('[aria-label="Remove Legend"]').click();
  assert.deepEqual(form.creatures.w1, { passives: [] });
  assert.deepEqual(pals.listPals(data(), one, form).map(line => line.text), ['Jetragon: passive skills']);
  assert.ok(document);
});

test('several Pals take a model, are copied and released', () => {
  const { view, press, form, MouseEvent, changes } = open([pal('w1'), pal('w2'), pal('w3', { box: 'party', kind: 'Anubis', name: 'Anubis' })]);
  view.querySelector('[data-box="palbox"]').click();
  view.querySelector('[data-action="select-all"]').click();
  press('Apply to 2 Pals');
  assert.deepEqual(Object.keys(changes().creatures), ['w1', 'w2']);
  assert.equal(changes().creatures.w1.level, 80);
  assert.equal(changes().creatures.w1.stars, undefined); // four already
  view.querySelector('[data-pal="w2"]').dispatchEvent(new MouseEvent('click', { ctrlKey: true, bubbles: true }));
  view.querySelector('[data-action="copy"]').click();
  assert.deepEqual(changes().copies, [{ from: 'w1', to: 'palbox', count: 1, changes: form.creatures.w1 }]);
  view.querySelector('[data-pal="w2"]').click();
  view.querySelector('[data-action="release"]').click();
  // A Pal that leaves is not changed first.
  assert.deepEqual([changes().release, Object.keys(changes().creatures)], [['w2'], ['w1']]);
});

test('the list is searched by name, passive skill and element', () => {
  const { view, Event } = open([pal('w1'), pal('w2', { kind: 'Anubis', name: 'Anubis', passives: [] })]);
  const find = text => { const search = view.querySelector('.se-search'); search.value = text; search.dispatchEvent(new Event('input')); return [...view.querySelectorAll('.se-pal')].map(node => node.dataset.pal); };
  assert.deepEqual([find('anub'), find('legend'), find('nobody'), find('')], [['w2'], ['w1'], [], ['w1', 'w2']]);
  const element = view.querySelector('[aria-label="Element"]');
  element.value = '8'; element.dispatchEvent(new Event('change'));
  assert.deepEqual([...view.querySelectorAll('.se-pal')].map(node => node.dataset.pal), ['w1']);
});
