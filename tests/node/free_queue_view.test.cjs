// GarlicTransfer Enhanced 0.5.1: the free-queue cards and the jailbroken PS5
// assistant (electron/enhanced/free_queue_view.js).
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { JSDOM } = require('jsdom');
const { checkLocalOracle } = require('../../electron/enhanced/local_oracle_check.cjs');

const html = fs.readFileSync(path.join(__dirname, '../../electron/index.html'), 'utf8')
  .replace(/<script[^>]*><\/script>/g, '');

function page(api = {}) {
  const dom = new JSDOM(html, { pretendToBeVisual: true });
  dom.window.HTMLDialogElement.prototype.showModal = function () { this.open = true; };
  dom.window.HTMLDialogElement.prototype.close = function () { this.open = false; };
  const view = require('../../electron/enhanced/free_queue_view.js');
  return { dom, document: dom.window.document, view, api };
}

test('a closed and empty free queue is a suspension, except for a Priority Queue member', () => {
  const { suspended } = require('../../electron/enhanced/free_queue_view.js');
  assert.equal(suspended({ freeQueueClosed: true, freeQueued: 0 }), true);
  assert.equal(suspended({ freeQueueClosed: true, freeQueued: 0 }, true), false);
  assert.equal(suspended({ freeQueueClosed: true, freeQueued: 312 }), false);
  assert.equal(suspended({ error: 'offline' }), false);
});

test('the cards follow the suspension and the oracle choice, and their buttons open the right place', () => {
  const { dom, document, view } = page();
  try {
    const opened = [];
    for (const item of document.querySelectorAll('.nav-item')) item.addEventListener('click', () => opened.push(item.dataset.page));
    view.wire(document, {});
    const cards = [...document.querySelectorAll('[data-free-queue]')];
    assert.deepEqual(cards.map(card => card.id), ['freeQueueCardDownload', 'freeQueueCardUpload', 'freeQueueCardHelp']);
    assert.ok(cards.every(card => card.hidden));
    document.dispatchEvent(new dom.window.CustomEvent('garlic-free-queue', { detail: { suspended: true } }));
    assert.ok(cards.every(card => !card.hidden));
    const remote = document.getElementById('useRemoteOracle');
    remote.checked = false;
    remote.dispatchEvent(new dom.window.Event('change'));
    assert.ok(cards.every(card => card.hidden), 'a jailbroken PS5 oracle does not need GarlicSaves');
    remote.checked = true;
    remote.dispatchEvent(new dom.window.Event('change'));
    cards[1].querySelector('[data-free-queue-action="help"]').click();
    assert.equal(document.getElementById('faqFreeQueue').open, true);
    cards[0].querySelector('[data-free-queue-action="local"]').click();
    assert.equal(document.getElementById('localOracleDialog').open, true);
    assert.deepEqual(opened, ['help', 'settings']);
  } finally {
    dom.window.close();
  }
});

test('the assistant switches to the tested PS5 only after its keys answer', async () => {
  const { dom, document, view } = page();
  try {
    let result = { ok: false, host: '192.168.1.30', steps: [{ id: 'helper', state: 'fail', detail: 'Could not connect to the PS5 payload listener' }, { id: 'keys', state: 'skip' }, { id: 'saves', state: 'skip' }] };
    const asked = [];
    let saved = 0;
    document.getElementById('settingsSave').addEventListener('click', () => saved++);
    const assistant = view.wireAssistant(document, { localOracleTest: async host => { asked.push(host); return result; } });
    assistant.show();
    const input = document.getElementById('localOracleHost');
    input.value = '192.168.1.30';
    document.getElementById('localOracleTestBtn').click();
    await new Promise(resolve => setTimeout(resolve, 0));
    assert.equal(document.getElementById('localOracleUseBtn').disabled, true);
    assert.equal(document.querySelectorAll('#localOracleResults li').length, 3);
    result = { ok: true, host: '192.168.1.30', steps: [{ id: 'helper', state: 'ok' }, { id: 'keys', state: 'ok' }, { id: 'saves', state: 'ok' }] };
    document.getElementById('localOracleTestBtn').click();
    await new Promise(resolve => setTimeout(resolve, 0));
    const use = document.getElementById('localOracleUseBtn');
    assert.equal(use.disabled, false);
    use.click();
    assert.equal(document.getElementById('oracleHost').value, '192.168.1.30');
    assert.equal(document.getElementById('useRemoteOracle').checked, false);
    assert.equal(saved, 1);
    assert.equal(document.getElementById('localOracleDialog').open, false);
    assert.deepEqual(asked, ['192.168.1.30', '192.168.1.30']);
  } finally {
    dom.window.close();
  }
});

test('the PS5 test sends the helper first and reports each service', async () => {
  const calls = [];
  const ok = await checkLocalOracle(' 192.168.1.30 ', {
    ensureTransfer: async (host, port) => { calls.push(`transfer ${host}:${port}`); },
    ensureSave: async host => { calls.push(`save ${host}`); },
    probe: async () => 40,
  });
  assert.equal(ok.ok, true);
  assert.deepEqual(ok.steps.map(step => `${step.id} ${step.state}`), ['helper ok', 'keys ok', 'saves ok']);
  assert.deepEqual(calls, ['transfer 192.168.1.30:9022', 'save 192.168.1.30']);
  const down = await checkLocalOracle('192.168.1.30', { ensureTransfer: async () => { throw new Error('no listener'); }, ensureSave: async () => {} });
  assert.equal(down.ok, false);
  assert.deepEqual(down.steps.map(step => step.state), ['fail', 'skip', 'skip']);
  const noSave = await checkLocalOracle('192.168.1.30', { ensureTransfer: async () => {}, ensureSave: async () => { throw new Error('9023 closed'); }, probe: async () => 40 });
  assert.equal(noSave.ok, true, 'transfers only need the keys');
  await assert.rejects(checkLocalOracle('my-ps5', { ensureTransfer: async () => {}, ensureSave: async () => {} }), /IPv4 address/);
});
