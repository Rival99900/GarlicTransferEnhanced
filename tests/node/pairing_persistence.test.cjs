const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const vm = require('node:vm');
const { EventEmitter } = require('node:events');
const { createRequire } = require('node:module');
const { pairingPrefixPath } = require('../../electron/pairing_store.cjs');

const filename = path.join(__dirname, '../../electron/main.cjs');
const actualRequire = createRequire(filename);
const identity = { hostId: 'AABBCCDDEEFF', systemVersion: '14220000' };
const tick = () => new Promise(resolve => setImmediate(resolve));

function putPairing(root) {
  const file = pairingPrefixPath(root, identity);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, Buffer.alloc(32, 7));
  return file;
}

function fixture(t, initialSettings = {}, mocks = {}) {
  const root = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), 'garlic-persistence-')));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  let settings = { uiLanguage: 'en', ...initialSettings };
  function launch() {
    const app = new EventEmitter(), routes = new Map(), children = [];
    app.getPath = () => root;
    app.getPreferredSystemLanguages = () => ['en-US'];
    app.whenReady = () => ({ then() {} });
    class Store {}
    const context = vm.createContext({ __dirname: path.dirname(filename), process, console, Buffer, setTimeout, clearTimeout,
      require(name) {
        if (mocks[name]) return mocks[name];
        if (name === 'electron') return { app, ipcMain: { handle: (name, handler) => routes.set(name, handler) }, dialog: {}, shell: {} };
        if (name === 'node:child_process') return { spawn(command, args, options) {
          const child = new EventEmitter();
          Object.assign(child, { command, args, options, input: '', exitCode: null, stdout: new EventEmitter(), stderr: new EventEmitter() });
          child.stdin = { writable: true, write: value => { child.input += value; }, end: value => { child.input += value || ''; } };
          child.kill = () => { child.exitCode = 0; };
          children.push(child);
          return child;
        } };
        if (name === './config.cjs') return { loadSettings: () => ({ ...settings }), saveSettings: value => { settings = { ...value }; } };
        if (name === './local_pc.cjs') return { LocalPcStore: Store };
        if (name === './account_store.cjs') return { AccountStore: Store };
        if (name === './local_helper.cjs') return { LocalHelper: class { async ensureTransfer() {} stop() {} } };
        if (name === './paths.cjs') return { resourceRoot: root, localWorkerElf: '', workDir: root, pythonBin: () => 'fixture-python' };
        if (name === './titles.cjs') return { titleName: title => title };
        return actualRequire(name);
      } });
    vm.runInContext(fs.readFileSync(filename, 'utf8'), context, { filename });
    const options = { ...identity, clientHost: '192.0.2.42', useRemoteOracle: false, oracleHost: '192.0.2.43', output: root };
    const call = (route, value) => routes.get(route)({}, value);
    const quit = () => app.emit('will-quit');
    return { context, children, options, call, quit };
  }
  return { root, launch };
}

async function completePairing(session) {
  session.context.startPairing({ ...session.options });
  await tick();
  assert.equal(session.children[0].args.some(arg => arg.includes('poc.dt_pair')), true);
  const file = JSON.parse(session.children[0].input).prefixPath;
  fs.writeFileSync(file, Buffer.alloc(32, 7));
  session.children[0].stdout.emit('data', Buffer.from('{"type":"paired"}\n'));
  session.children[0].emit('close', 0);
  assert.equal(session.call('transfer:pair-status', identity), true);
  assert.equal(session.call('transfer:pair-info', identity).status, 'paired');
  assert.equal(session.call('transfer:pair-infos', [identity])[0].status, 'paired');
  return file;
}

test('default pairing survives quitting and a new launch browses without pairing again', async t => {
  const f = fixture(t);
  const first = f.launch();
  const file = await completePairing(first);
  assert.equal(file, pairingPrefixPath(f.root, identity), 'Use the same persistent location as v0.4.4');
  first.quit();
  assert.equal(fs.statSync(file).size, 32);

  const second = f.launch();
  assert.equal(second.call('transfer:pair-status', identity), true);
  second.context.startDownload({ ...second.options, approvalPrefixPath: 'renderer-selected-file', rememberPairing: false });
  await tick();
  assert.equal(second.children.length, 1);
  assert.equal(second.children[0].args.includes('poc.dt_backend'), true);
  assert.equal(JSON.parse(second.children[0].input).approvalPrefixPath, file);
  second.quit();
  assert.equal(fs.existsSync(file), true);
});

test('disabled remembering uses a fresh session and cleans only temporary pairing on quit', async t => {
  const f = fixture(t, { rememberPairing: false });
  const saved = putPairing(f.root);
  const first = f.launch();
  assert.equal(first.call('transfer:pair-status', identity), false, 'Ignore persistent records while disabled');
  const temporary = await completePairing(first);
  assert.notEqual(temporary, saved);
  first.quit();
  assert.equal(fs.existsSync(temporary), false);
  assert.equal(fs.statSync(saved).size, 32);

  const second = f.launch();
  assert.equal(second.call('transfer:pair-status', identity), false);
  const next = await completePairing(second);
  assert.notEqual(next, temporary);
  second.quit();
});

test('the remember switch applies at once and preserves earlier persistent pairings', t => {
  const f = fixture(t);
  const saved = putPairing(f.root);
  const first = f.launch();
  assert.equal(first.call('transfer:pair-status', identity), true);
  first.call('settings:set', { rememberPairing: false, uiLanguage: 'en' });
  assert.equal(first.call('transfer:pair-status', identity), false, 'Turning it off stops using saved pairings');
  first.quit();
  assert.equal(fs.existsSync(saved), true, 'Turning it off does not delete them');

  const second = f.launch();
  assert.equal(second.call('transfer:pair-status', identity), false);
  second.call('settings:set', { rememberPairing: true, uiLanguage: 'en' });
  assert.equal(second.call('transfer:pair-status', identity), true);
  second.quit();

  const third = f.launch();
  assert.equal(third.call('transfer:pair-status', identity), true);
  third.quit();
});

test('a switch change during a transfer waits for the transfer to end', async t => {
  const f = fixture(t);
  putPairing(f.root);
  const session = f.launch();
  session.context.startDownload({ ...session.options });
  await tick();
  session.call('settings:set', { rememberPairing: false, uiLanguage: 'en' });
  assert.equal(session.call('transfer:pair-status', identity), true, 'The running transfer keeps its storage');
  session.children[0].emit('close', 0);
  assert.equal(session.call('transfer:pair-status', identity), false);
  session.quit();
});

test('a refused saved pairing is set aside and pairing starts again', async t => {
  const f = fixture(t);
  const saved = putPairing(f.root);
  const session = f.launch();
  session.context.startDownload({ ...session.options });
  await tick();
  const backend = session.children[0];
  assert.equal(backend.args.includes('poc.dt_backend'), true);
  backend.stdout.emit('data', JSON.stringify({ type: 'pairingRejected', result: 17 }) + '\n');
  backend.stdout.emit('data', JSON.stringify({ type: 'error', message: 'RuntimeError: client rejected Data Transfer with result 0x11.' }) + '\n');
  backend.emit('close', 1);
  await tick();
  assert.equal(fs.existsSync(saved), false, 'The refused pairing is no longer used');
  assert.equal(fs.readdirSync(path.dirname(saved)).some(name => name.startsWith('pairing-prefix.refused-')), true);
  assert.equal(session.children.length, 2);
  assert.equal(session.children[1].args.some(arg => arg.includes('poc.dt_pair')), true, 'Pairing starts again');
  session.quit();
});

test('forget saved pairings removes them and refuses during a transfer', async t => {
  const f = fixture(t);
  const saved = putPairing(f.root);
  const session = f.launch();
  assert.equal(session.call('enhanced:forget-pairings').forgotten, 1);
  assert.equal(fs.existsSync(saved), false);
  putPairing(f.root);
  session.context.startDownload({ ...session.options });
  await tick();
  assert.throws(() => session.call('enhanced:forget-pairings'), /Finish the current transfer/);
  session.quit();
});

test('a saved pairing cannot skip pairing for a different console or firmware', async t => {
  const f = fixture(t);
  putPairing(f.root);
  for (const change of [{ hostId: '000000000001' }, { systemVersion: '14230000' }]) {
    const session = f.launch();
    session.context.startDownload({ ...session.options, ...change });
    await tick();
    assert.equal(session.children.length, 1);
    assert.equal(session.children[0].args.some(arg => arg.includes('poc.dt_pair')), true);
    session.quit();
  }
});

test('a saved pairing the PS5 refuses is set aside, the real error is shown and pairing starts again', async t => {
  const f = fixture(t);
  const saved = putPairing(f.root);
  const session = f.launch();
  const events = [];
  vm.runInContext('send = (type, detail = {}) => recordSent(type, detail);', Object.assign(session.context, {
    recordSent: (type, detail) => events.push({ type, ...detail }),
  }));
  session.context.startDownload({ ...session.options });
  await tick();
  const backend = session.children[0];
  assert.equal(backend.args.includes('poc.dt_backend'), true);
  backend.stdout.emit('data', Buffer.from([
    '{"type":"pairingRejected","result":17,"message":"The PS5 refused the saved pairing."}',
    '{"type":"error","message":"RuntimeError: client rejected Data Transfer with result 0x11. Stored pairing may be for a different PSN user; pair this PS5 again."}',
    '',
  ].join('\n')));
  backend.emit('close', 1);
  await tick();
  assert.equal(fs.existsSync(saved), false, 'the refused pairing is no longer used');
  const kept = fs.readdirSync(path.dirname(saved));
  assert.equal(kept.length, 1);
  assert.match(kept[0], /^pairing-prefix\.refused-.+\.bin$/);
  const errors = events.filter(event => event.type === 'error').map(event => event.message);
  assert.deepEqual(errors, ['RuntimeError: client rejected Data Transfer with result 0x11. Stored pairing may be for a different PSN user; pair this PS5 again.']);
  assert.equal(errors.some(message => /exited with status/.test(message)), false);
  assert.equal(session.children.length, 2);
  assert.equal(session.children[1].args.some(arg => arg.includes('poc.dt_pair')), true, 'pairing starts again');
  assert.equal(session.call('transfer:pair-status', identity), false);
  session.quit();
});


test('pairing through GarlicSaves sends the relay, not the local oracle IP, to Python', async t => {
  const relay = { port: 45678, sockets: new Set(), server: { close() {} } };
  const session = fixture(t, {}, {
    './remote_oracle.cjs': { startRemoteOracle: async () => relay, stopRemoteOracle() {} },
    './enhanced/free_queue.cjs': { ...actualRequire('./enhanced/free_queue.cjs'),
      createFreeQueueGate: () => ({ check: async () => ({ suspended: false }) }) },
  }).launch();
  session.context.startPairing({ ...session.options, useRemoteOracle: true, workerKey: 'worker-key',
    serverUrl: 'https://garlicsaves.example' });
  for (let i = 0; i < 10 && !session.children.length; i++) await tick();
  assert.equal(session.children.length, 1);
  const input = JSON.parse(session.children[0].input);
  assert.equal(input.oracleHost, '127.0.0.1');
  assert.equal(input.oraclePort, 45678);
  session.quit();
});

test('pairing with the local oracle sends its IP from Settings to Python', async t => {
  const session = fixture(t).launch();
  session.context.startPairing({ ...session.options });
  for (let i = 0; i < 10 && !session.children.length; i++) await tick();
  const input = JSON.parse(session.children[0].input);
  assert.equal(input.oracleHost, '192.0.2.43');
  assert.equal(input.oraclePort, 9022);
  session.quit();
});
