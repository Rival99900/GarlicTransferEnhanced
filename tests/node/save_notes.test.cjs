const test = require('node:test');
const assert = require('node:assert/strict');
const notes = require('../../electron/enhanced/save_notes.js');

function memoryStorage() {
  const data = new Map();
  return { getItem: key => (data.has(key) ? data.get(key) : null), setItem: (key, value) => data.set(key, String(value)) };
}

const save = (id, file = 'SAVEDATA00') => ({ entry: { id, title: 'PPSA00001' }, file: { file } });

// GarlicTransfer Enhanced 0.5.0: notes and favourites per save.
test('a note and a star are kept per save, and removed when both are empty', () => {
  const storage = memoryStorage();
  assert.deepEqual(notes.get(save('1'), storage), { star: false, note: '' });
  notes.set(save('1'), { star: true, note: '  before   the boss ' }, storage);
  assert.deepEqual(notes.get(save('1'), storage), { star: true, note: 'before the boss' });
  assert.deepEqual(notes.get(save('2'), storage), { star: false, note: '' });
  notes.set(save('1'), { star: false, note: '' }, storage);
  assert.equal(storage.getItem('gte.saveNotes'), '{}');
  notes.set(save('3'), { note: 'x'.repeat(500) }, storage);
  assert.equal(notes.get(save('3'), storage).note.length, notes.NOTE_LIMIT);
});

test('the Library filter finds notes and keeps only favourites when asked', () => {
  const storage = memoryStorage();
  const saves = [save('1'), save('2'), save('3')];
  notes.set(saves[0], { star: true, note: '100 %' }, storage);
  notes.set(saves[1], { note: 'before the boss' }, storage);
  assert.equal(notes.filter(saves, {}, storage).length, 3);
  assert.deepEqual(notes.filter(saves, { query: 'BOSS' }, storage), [saves[1]]);
  assert.deepEqual(notes.filter(saves, { favourites: true }, storage), [saves[0]]);
  assert.deepEqual(notes.filter(saves, { query: 'zzz', alsoMatches: item => item === saves[2] }, storage), [saves[2]]);
  const broken = memoryStorage();
  broken.setItem('gte.saveNotes', 'not json');
  assert.equal(notes.filter(saves, { favourites: true }, broken).length, 0);
});
