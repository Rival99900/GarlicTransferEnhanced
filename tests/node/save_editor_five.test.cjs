// Garage page of the GTA V save editor (0.6.5): what is sent, what is listed, and what is refused.
const { test } = require('node:test');
const assert = require('node:assert/strict');
const five = require('../../dist/ui/enhanced/save_editor_five.js');
const cars = require('../../dist/ui/enhanced/save_editor_cars.js');

const row = ['0000000A', 'Adder', 'Super', 10, [['engine', 0, 4], ['brakes', 4, 3], ['suspension', 9, 0], ['horn', 20, 58]], [['spoiler', 'Spoiler', 2, ['Low', 'High']]], null];
const data = { vehicles: [row, ['0000000B', 'Jetmax', 'Boats']], paints: [[0, 'Metallic', 'Black', '080808'], [5, 'Matte', 'Red', 'aa0000']] };
const parked = () => ({ id: 'g0-0', place: 'House, place 1', kind: 'Road', canPark: true, model: '0000000A', name: 'Adder', paint: [0, 0, 0, 156, 0, 0], smoke: [255, 255, 255], neon: [0, 0, 0], sides: 0, tint: 255, wheels: 7, tyres: 0, plate: 'GTE 960', style: 1, kit: true, parts: { engine: 255, brakes: 6, spoiler: 255 } });
const character = () => ({ parking: [parked(), { id: 'y0', place: 'Dock', kind: 'Boats', canPark: true, model: '', name: '' }] });

test('a choice put back as it was is not a change', () => {
  const form = { parking: { 'g0-0': { paint: { 0: 0 }, parts: { brakes: 6 }, tint: 255, plate: 'GTE 960' }, y0: { empty: true } } };
  assert.equal(five.collectParking(data, character(), form), null);
  assert.deepEqual(five.listParking(data, character(), form), []);
});

test('only what changed is sent, for each place', () => {
  const form = { parking: { 'g0-0': { paint: { 0: 5, 1: 0 }, parts: { engine: 3, brakes: 6 }, neon: [1, 2, 3] }, y0: { model: '0000000B' } } };
  assert.deepEqual(five.collectParking(data, character(), form), { 'g0-0': { paint: { 0: 5 }, parts: { engine: 3 }, neon: [1, 2, 3] }, y0: { model: '0000000B' } });
  const lines = five.listParking(data, character(), form);
  assert.deepEqual(lines.map(line => line.text), ['House, place 1: Adder paint, 1 part, look', 'Dock: Jetmax parked']);
  lines[0].undo(form);
  assert.deepEqual(Object.keys(form.parking), ['y0']);
});

test('a new vehicle starts from its own look, not from the one of the old car', () => {
  const place = { ...parked(), paint: [5, 5, 5, 5, 5, 5], parts: { engine: 3 }, plate: 'OLD' };
  const now = five.placeNow(data, place, { model: '0000000A', parts: { engine: 2 } });
  assert.deepEqual([now.paint[0], now.paint[3], now.parts, now.plate, now.wheels], [0, 156, { engine: 2 }, '', 7]);
  assert.equal(five.placeNow(data, place, { empty: true }).model, '');
});

test('every upgrade takes the last level, and leaves out what the car does not have', () => {
  assert.deepEqual(five.everyUpgrade(row), { turbo: 1, xenon_lights: 1, engine: 3, brakes: 6 });
  assert.equal(five.plateProblem('RIVAL 96'), '');
  assert.notEqual(five.plateProblem('É'), '');
});

test('the class of the game decides the shape: a Jetmax is a boat', () => {
  assert.deepEqual([['Jetmax', 'Boats'], ['Swift', 'Helicopters'], ['Bati 801', 'Motorcycles'], ['Rhino Tank', 'Military']].map(([name, kind]) => cars.bodyOf({ name, class: kind })), ['boat', 'helicopter', 'bike', 'tank']);
});
