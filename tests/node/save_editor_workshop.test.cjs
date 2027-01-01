'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const { JSDOM } = require('jsdom');
const bench = require('../../dist/ui/enhanced/save_editor_workshop.js');
const guns = require('../../dist/ui/enhanced/save_editor_guns.js');
const items = require('../../dist/ui/enhanced/save_editor_items.js');
const catalog = require('../../src-tauri/core/data/save-editors/resident-evil/requiem.json');

const socket = (id, name, levels, parts, now = null) => ({ id, place: id.slice(-1), name, levels, parts, now });
const character = () => ({
  name: 'Leon', fields: [], inventory: [{ ref: 'bag3:1', name: 'Alligator Snapper', quantity: 4 }], panels: [],
  workshop: [{
    ref: 'bag3:1', code: 'it10_00_006', name: 'Alligator Snapper', who: 'Leon', rounds: 4, most: 15, ammo: 'Handgun Ammo', shop: [],
    sockets: [
      socket('SocketE', 'Muzzle and barrel', 3, [{ code: 'it30_00_507', name: 'Compensator', gives: 'Power', seen: true }], { code: 'it30_00_507', level: 1 }),
      socket('SocketN', 'Charm', 1, [{ code: 'it30_00_702', name: 'Connoisseur Charm', gives: '', seen: true }, { code: 'it30_00_703', name: 'Cute Bear Charm', gives: '', seen: false }]),
    ],
  }],
});

function open() {
  const { document, Event } = new JSDOM('<body></body>').window;
  const ctx = { character: character(), form: items.emptyForm(), view: {}, act: (_, edit) => { edit(ctx.form); ctx.box.redraw(); }, typed: (_, edit) => edit(ctx.form) };
  ctx.box = bench.workshopView(document, ctx);
  document.body.append(ctx.box);
  return { ctx, Event, card: id => ctx.box.querySelector(`[data-socket="${id}"]`), changes: () => bench.collectWorkshop(ctx.character, ctx.form) };
}

test('every weapon of the game has its shape, with a place for each part', () => {
  for (const [code] of catalog.Weapons.filter(([code]) => !/^it10_10/.test(code))) {
    assert.ok(guns.known(code), code);
    const shape = guns.shapeOf(code);
    assert.ok(shape.faces.length > 100 && shape.size.every(Number.isFinite), code);
  }
  const plain = guns.shapeOf('it10_00_006');
  const fitted = guns.shapeOf('it10_00_006', { E: { code: 'it30_00_507' }, N: { code: 'it30_00_702' } });
  assert.ok(fitted.faces.length > plain.faces.length);
  assert.equal(fitted.spots.E.length, 3);
});

test('a level and a charm go into the changes, and come out again', () => {
  const { ctx, Event, card, changes } = open();
  assert.deepEqual(changes(), {});
  [...card('SocketE').querySelectorAll('button')].at(-1).click();
  const choice = card('SocketN').querySelector('select');
  choice.value = 'it30_00_703';
  choice.dispatchEvent(new Event('change'));
  assert.deepEqual(changes(), { 'bag3:1': { SocketE: { code: 'it30_00_507', level: 3 }, SocketN: { code: 'it30_00_703', level: 1 } } });
  const lines = bench.listWorkshop(ctx.character, ctx.form);
  assert.deepEqual(lines.map(line => line.text), ['Alligator Snapper: Compensator ★', 'Alligator Snapper: Cute Bear Charm']);
  for (const line of lines) line.undo(ctx.form);
  assert.deepEqual(changes(), {});
});

test('a part taken off is asked as nothing, and a full magazine fills the weapon', () => {
  const { ctx, Event, card, changes } = open();
  const choice = card('SocketE').querySelector('select');
  choice.value = '';
  choice.dispatchEvent(new Event('change'));
  assert.deepEqual(changes(), { 'bag3:1': { SocketE: null } });
  [...ctx.box.querySelectorAll('.se-workshop-foot button')].find(one => one.textContent === 'Full').click();
  assert.equal(ctx.form.quantities['bag3:1'], 15);
});

test('the quick change is known as done, and taken back', () => {
  const one = character();
  const form = items.emptyForm();
  const best = { workshop: { 'bag3:1': { SocketE: { code: 'it30_00_507', level: 3 } } } };
  assert.equal(items.isApplied(one, form, best), false);
  items.applyPreset(form, best);
  assert.equal(items.isApplied(one, form, best), true);
  assert.equal(items.pieces(one, best)[0].label, 'Alligator Snapper');
  items.takeBack(form, best);
  assert.deepEqual(bench.collectWorkshop(one, form), {});
});
