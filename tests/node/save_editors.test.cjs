// Save Editor (0.6.0): the main-process side (save_editors.cjs) and the page logic.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { EventEmitter } = require('node:events');
const { createSaveEditors, registerSaveEditors } = require('../../electron/enhanced/save_editors.cjs');
const page = require('../../electron/enhanced/save_editor_page.js');

const LIST = { schema: 1, groups: [{ id: 'dark-souls', name: 'Dark Souls', editors: [{ id: 'dark-souls-2', titleIds: ['CUSA01589'], unsupportedTitleIds: [] }] }], setAside: [] };

// A spawn that answers like save-editors/run.py.
function fakeSpawn(answers, calls = []) {
  return (command, args) => {
    const child = new EventEmitter();
    child.stdout = new EventEmitter();
    child.stderr = new EventEmitter();
    let input = '';
    child.stdin = { end: text => { input = text || ''; } };
    child.kill = () => {};
    setImmediate(() => {
      calls.push({ command, args, input });
      const answer = answers[args[1]];
      const reply = typeof answer === 'function' ? answer(args, input) : answer;
      child.stdout.emit('data', `${JSON.stringify(reply)}\n`);
      child.emit('close', reply.ok ? 0 : 2);
    });
    return child;
  };
}

function temp() { return fs.mkdtempSync(path.join(os.tmpdir(), 'gte-se-')); }

test('apply copies the save files to a backup first and logs the change', async () => {
  const userData = temp();
  const save = temp();
  fs.writeFileSync(path.join(save, 'userdata0001'), 'before');
  fs.writeFileSync(path.join(save, 'backup0001'), 'before');
  fs.writeFileSync(path.join(save, 'notes.txt'), 'not a save file');
  const calls = [];
  const service = createSaveEditors({
    python: 'python3', resourceRoot: '/app', userData, env: () => ({}),
    now: () => new Date('2026-12-21T10:00:00Z'),
    spawnImpl: fakeSpawn({
      list: { ok: true, result: LIST },
      apply: () => {
        fs.writeFileSync(path.join(save, 'userdata0001'), 'after');
        return { ok: true, result: { written: ['userdata0001'], changes: ['Vigor = 30', 'Level = 57'] } };
      },
    }, calls),
  });
  const result = await service.apply({ editor: 'dark-souls-2', target: save, changes: { character: 'userdata0001', fields: { Vigor: 30 } } });
  assert.deepEqual(result.written, ['userdata0001']);
  assert.equal(fs.readFileSync(path.join(result.backup, 'userdata0001'), 'utf8'), 'before');
  assert.ok(fs.existsSync(path.join(result.backup, 'backup0001')));
  assert.ok(!fs.existsSync(path.join(result.backup, 'notes.txt')));
  assert.deepEqual(JSON.parse(calls.find(call => call.args[1] === 'apply').input), { character: 'userdata0001', fields: { Vigor: 30 } });
  assert.match(service.readLog(), /\[dark-souls-2\] saved userdata0001 .*Vigor = 30; Level = 57/);
});

test('an unknown editor is refused before anything runs', async () => {
  const calls = [];
  const service = createSaveEditors({ python: 'python3', resourceRoot: '/app', userData: temp(), spawnImpl: fakeSpawn({ list: { ok: true, result: LIST } }, calls) });
  await assert.rejects(service.inspect({ editor: 'lies-of-p', target: '/x' }), /Unknown save editor/);
  assert.deepEqual(calls.map(call => call.args[1]), ['list']);
});

test('the editor error reaches the page and the Save Editor log', async () => {
  const service = createSaveEditors({
    python: 'python3', resourceRoot: '/app', userData: temp(),
    spawnImpl: fakeSpawn({ list: { ok: true, result: LIST }, inspect: { ok: false, error: 'No Dark Souls II character found.' } }),
  });
  await assert.rejects(service.inspect({ editor: 'dark-souls-2', target: '/somewhere/save' }), /No Dark Souls II character found/);
  assert.match(service.readLog(), /could not open save: No Dark Souls II character found/);
});

test('the save folder is found inside a decrypted workspace', async () => {
  const root = temp();
  const deep = path.join(root, 'PS4', 'SAVEDATA', 'CUSA01589');
  fs.mkdirSync(deep, { recursive: true });
  fs.writeFileSync(path.join(deep, 'userdata0001'), '');
  const service = createSaveEditors({ python: 'python3', resourceRoot: '/app', userData: temp() });
  assert.equal(await service.findSaveFolder(root), deep);
  assert.equal(await service.findSaveFolder(temp()), null);
});

test('the IPC handlers are registered', () => {
  const handlers = new Map();
  registerSaveEditors({ ipcMain: { handle: (name, fn) => handlers.set(name, fn) }, dialog: {}, shell: {}, BrowserWindow: {}, service: {} });
  for (const name of ['list', 'inspect', 'apply', 'catalog', 'find', 'log', 'note', 'show-backups', 'choose']) {
    assert.ok(handlers.has(`save-editors:${name}`), name);
  }
});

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

test('Library saves are matched by their CUSA title, PPSA ones are reported apart', () => {
  const editor = { titleIds: ['CUSA18723'], unsupportedTitleIds: ['PPSA04608'] };
  const saves = [{ titleId: 'CUSA18723' }, { titleId: 'ppsa04608' }, { titleId: 'CUSA00001' }];
  const { usable, unsupported } = page.matchingSaves(saves, editor);
  assert.equal(usable.length, 1);
  assert.equal(unsupported.length, 1);
});

test('the bug report adds the Save Editor log, masked, with the activity log', () => {
  const { buildBugReport } = require('../../electron/enhanced/bug_report.cjs');
  const report = options => buildBugReport({ app: { version: '0.6.0' }, settings: {}, log: 'now',
    saveEditorLog: '[dark-souls-2] saved userdata0001 from 192.168.1.20', problem: options }).toString('latin1');
  const text = report({ includeLog: true, includeHistory: false, area: 'saveEditor' });
  assert.match(text, /save-editor\.log/);
  assert.doesNotMatch(text, /192\.168\.1\.20/);
  assert.doesNotMatch(report({ includeLog: false, includeHistory: false }), /save-editor\.log/);
});
