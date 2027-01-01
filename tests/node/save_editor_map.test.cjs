'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const { JSDOM } = require('jsdom');
const maps = require('../../dist/ui/enhanced/save_editor_map.js');

const map = {
  title: 'What you have not picked up yet', note: '', streets: [[10, 20]],
  zones: [{ name: 'Downtown', box: [-500, 0, 500, 1000] }, { name: 'Viceport', box: [-500, -1000, 500, 0] }],
  marks: [{ id: 3, name: 'Hidden package', zone: 'Downtown', x: 100, y: 200, z: 4 }, { id: 9, name: 'Hidden package', zone: 'Viceport', x: -50, y: -300, z: 12 }],
};

function context() {
  const ctx = { character: { map }, form: { found: {} }, view: {}, act: (name, edit) => { edit(ctx.form); ctx.box?.redraw(); } };
  const { document } = new JSDOM('<body></body>').window;
  ctx.box = maps.mapView(document, ctx);
  document.body.append(ctx.box);
  return ctx;
}

test('the plan is as large as the city, with north up', () => {
  const whole = maps.wholeCity(map);
  assert.deepEqual(whole, { x: -1120, y: -1120, size: 2240, ratio: 1 });
  const near = maps.zoomed(whole, whole, 2, -1120, -1120);
  assert.deepEqual([near.x, near.y, near.size], [-1120, -1120, 1120]);
  assert.equal(maps.zoomed(near, whole, 0.1).size, whole.size);
});

test('a place marked as found goes into the changes, and comes back', () => {
  const ctx = context();
  assert.equal(ctx.box.querySelectorAll('.se-map-pin').length, 2);
  ctx.box.querySelector('.se-map-mark .se-small').click();
  assert.deepEqual(maps.collectMap(ctx.character, ctx.form), [3]);
  assert.equal(ctx.box.querySelectorAll('.se-map-pin.se-found').length, 1);
  const [line] = maps.listMap(ctx.character, ctx.form);
  assert.equal(line.text, 'Hidden package in Downtown: found');
  line.undo(ctx.form);
  assert.deepEqual(maps.collectMap(ctx.character, ctx.form), []);
});

test('all but one leaves the last for the game, and the search finds a place', () => {
  const ctx = context();
  [...ctx.box.querySelectorAll('button')].find(one => one.textContent === 'All but one').click();
  assert.deepEqual(maps.collectMap(ctx.character, ctx.form), [3]);
  const search = ctx.box.querySelector('.se-search');
  search.value = 'viceport';
  search.dispatchEvent(new (search.ownerDocument.defaultView.Event)('input'));
  assert.equal(ctx.box.querySelectorAll('.se-map-mark').length, 1);
});
