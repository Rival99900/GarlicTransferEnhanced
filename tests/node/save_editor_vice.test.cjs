// Garage and Look pages of the GTA VI save editor (0.6.2): what is sent, and the shapes of the cars.
const test = require('node:test');
const assert = require('node:assert/strict');
const cars = require('../../dist/ui/enhanced/save_editor_cars.js');
const vice = require('../../dist/ui/enhanced/save_editor_vice.js');

const garage = changes => ({ garage: { ...vice.emptyGarage(), ...changes } });

test('the garage sends only what changed, without what is only for the page', () => {
  assert.equal(vice.collectGarage({}), null);
  assert.equal(vice.collectGarage(garage({ cars: { a: { mods: {} } } })), null);
  assert.deepEqual(vice.collectGarage(garage({
    cars: { a: { plate: 'GTE 960', mods: { spoiler: 3 } }, b: { plate: 'ABC' } }, remove: { b: true },
    add: [{ name: 'Akane', class: 'Coupes', colour: '#ff0000', model: 'c1e908d2', plate: 'GTE 960' }],
  })), { cars: { a: { plate: 'GTE 960', mods: { spoiler: 3 } } }, remove: ['b'], add: [{ model: 'c1e908d2', plate: 'GTE 960' }] });
});

test('each change of the garage and of the look is listed and can be undone alone', () => {
  const form = { ...garage({ cars: { a: { plate: 'GTE 960' } }, remove: { b: true }, add: [{ name: 'Akane' }] }), look: { name: 'Vicki', parts: ['Face', 'Hair'] } };
  const lines = vice.listVice({ garage: { cars: [{ id: 'a', name: 'Buffalo' }, { id: 'b', name: 'Emerus' }] } }, form);
  assert.deepEqual(lines.map(line => line.text), ['Buffalo: plate GTE 960', 'Emerus: removed', 'Add Akane', 'Look: Vicki (face, hair)']);
  lines.forEach(line => line.undo(form));
  assert.equal(vice.collectGarage(form), null);
  assert.equal(form.look, null);
});

test('a plate is checked before the game sees it', () => {
  for (const plate of ['GTE 960', 'abc 123', 'ABCDEFGH']) assert.equal(vice.plateProblem(plate), '', plate);
  for (const plate of ['', 'GTE-960', 'ABCD 123', 'A B C', 'ABCDEFGHI', 'ABC']) assert.notEqual(vice.plateProblem(plate), '', plate);
});

test('every kind of vehicle has a closed shape of a sensible size', () => {
  const kinds = ['coupe', 'sports', 'super', 'muscle', 'sedan', 'suv', 'pickup', 'offroad', 'van', 'truck', 'military', 'tank', 'bike', 'helicopter', 'plane', 'boat'];
  for (const kind of kinds) {
    const mesh = cars.meshOf(kind, { plate: 'GTE  960' });
    const numbers = Object.values(mesh).find(value => value instanceof Float32Array);
    assert.ok(numbers && numbers.length > 900, kind);
    assert.ok(numbers.every(Number.isFinite), kind);
  }
});

test('a normal car has no police lights, a police one does', () => {
  const size = options => Object.values(cars.meshOf('sedan', options)).find(value => value instanceof Float32Array).length;
  assert.ok(size({ police: true }) > size({ police: false }));
});
