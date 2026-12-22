'use strict';

// GarlicTransfer Enhanced 0.5.5: Library filters (A7), upload queue (A4),
// PS5 / Library comparison (A5), network steps (A3), Chromebook (A10),
// tester mode in the bug report (A9) and the notes in History (A8).
const test = require('node:test');
const assert = require('node:assert/strict');
const filters = require('../../dist/ui/enhanced/library_filters.js');
const queue = require('../../dist/ui/enhanced/upload_queue.js');
const { compare } = require('../../dist/ui/enhanced/save_compare.js');
const notes = require('../../dist/ui/enhanced/save_notes.js');

const MIB = 1024 * 1024;
const save = (title, size, modifiedAt, name = title) => ({ entry: { title, name, files: [{ file: 'sdimg_x', size, modifiedAt }] }, file: { file: 'sdimg_x', size, modifiedAt } });

test('A7: platform and size filters, then the sort, keep equal saves in their order', () => {
  const saves = [save('PPSA01325', 2 * MIB, 300, 'Zelda'), save('CUSA00001', 512, 100, 'Bloodborne'), save('PPSA00002', 200 * MIB, 200, 'Astro')];
  const titles = list => list.map(item => item.entry.title);
  assert.deepEqual(titles(filters.apply(saves, { platform: 'ps4' })), ['CUSA00001']);
  assert.deepEqual(titles(filters.apply(saves, { size: 'medium' })), ['PPSA01325']);
  assert.deepEqual(titles(filters.apply(saves, { size: 'large', platform: 'ps5' })), ['PPSA00002']);
  assert.deepEqual(titles(filters.apply(saves, { sort: 'newest' })), ['PPSA01325', 'PPSA00002', 'CUSA00001']);
  assert.deepEqual(titles(filters.apply(saves, { sort: 'oldest' })), ['CUSA00001', 'PPSA00002', 'PPSA01325']);
  assert.deepEqual(titles(filters.apply(saves, { sort: 'name' })), ['PPSA00002', 'CUSA00001', 'PPSA01325']);
  assert.deepEqual(titles(filters.apply(saves, { sort: 'largest' })), ['PPSA00002', 'PPSA01325', 'CUSA00001']);
  assert.deepEqual(filters.apply(saves, { platform: 'xbox', size: 'huge', sort: 'random' }), saves, 'unknown choices are the defaults');
  assert.equal(filters.active({ sort: 'newest' }), false);
  assert.equal(filters.active({ platform: 'ps5' }), true);
});

test('A7: the choices are kept, and the search finds an Account ID', () => {
  const data = new Map();
  const storage = { getItem: key => data.get(key) ?? null, setItem: (key, value) => data.set(key, value) };
  filters.save({ platform: 'ps4', size: 'small', sort: 'name' }, storage);
  assert.deepEqual(filters.read(storage), { platform: 'ps4', size: 'small', sort: 'name' });
  const { matches } = require('../../dist/ui/download_search.js');
  assert.ok(matches({ title: 'PPSA01325', accountId: '0123456789abcdef', files: [] }, '89ABCDEF'));
});

test('A4: a queue sends one save per transfer, goes on after an error and sums up', () => {
  const base = { userId: '11223344', storage: true, uploadKind: 'save', entryIds: [1, 2, 3] };
  const item = queue.create({ base, entryIds: [1, 2, 3], saves: [{ id: 1, title: 'PPSA00001' }, { id: 2, title: 'PPSA00002' }, { id: 3, title: 'CUSA00003' }], id: 'qtest' });
  const first = queue.request(item, 0);
  assert.deepEqual([first.entryIds, first.historyTitles, first.historyQueue, first.storage], [[1], ['PPSA00001'], { id: 'qtest', index: 1, size: 3 }, true]);
  queue.record(item, 'error', 'PS5 error');
  assert.equal(queue.next(item), 1);
  queue.request(item, 1); queue.record(item, 'done');
  queue.request(item, 2); queue.record(item, 'done');
  assert.equal(queue.next(item), null);
  assert.deepEqual(queue.summary(item), { done: 2, failed: 1, left: 0 });
});

test('A4: History groups the transfers of a queue where the first one was', () => {
  const entries = [{ kind: 'download' }, { kind: 'upload', queue: { id: 'q1', index: 2, size: 2 } }, { kind: 'upload' }, { kind: 'upload', queue: { id: 'q1', index: 1, size: 2 } }];
  const grouped = queue.groupHistory(entries);
  assert.equal(grouped.length, 3);
  assert.deepEqual(grouped[1].queue, { id: 'q1', size: 2 });
  assert.equal(grouped[1].entries.length, 2);
});

test('A5: only on the PS5, only on the PC, on both with the size compared', () => {
  const ps5 = [
    { id: 1, kind: 'save', owner: 'AA', title: 'PPSA00001', size: 10 },
    { id: 2, kind: 'save', owner: 'aa', title: 'PPSA00002', size: 20 },
    { id: 3, kind: 'save', owner: 'bb', title: 'PPSA00002', size: 30 },
    { id: 9, kind: 'app', owner: 'aa', title: 'PPSA09999' },
  ];
  const library = [
    { owner: 'aa', title: 'ppsa00002', files: [{ size: 20, modifiedAt: 1 }] },
    { owner: 'bb', title: 'PPSA00002', files: [{ size: 31, modifiedAt: 1 }] },
    { owner: 'aa', title: 'CUSA00004', files: [{ size: 5, modifiedAt: 1 }] },
  ];
  const result = compare(ps5, library);
  assert.deepEqual(result.ps5Only.map(entry => entry.id), [1]);
  assert.deepEqual(result.pcOnly.map(entry => entry.title), ['CUSA00004']);
  assert.deepEqual(result.both.map(pair => [pair.ps5.id, pair.sameSize]), [[2, true], [3, false]]);
});

test('A8: History shows the notes of the games it moved', () => {
  const data = new Map();
  const storage = { getItem: key => data.get(key) ?? null, setItem: (key, value) => data.set(key, value) };
  notes.set({ entry: { title: 'PPSA01325', id: 4 }, file: { file: 'sdimg_a' } }, { star: true, note: 'before the boss' }, storage);
  notes.set({ entry: { title: 'PPSA01325', id: 5 }, file: { file: 'sdimg_b' } }, { star: false, note: 'before the boss' }, storage);
  notes.set({ entry: { title: 'CUSA00001', id: 6 }, file: { file: 'x' } }, { star: true, note: '' }, storage);
  assert.deepEqual(notes.forTitles(['ppsa01325', 'CUSA00001'], storage), [{ title: 'PPSA01325', note: 'before the boss' }]);
});
