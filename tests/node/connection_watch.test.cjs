'use strict';

const test = require('node:test');
const assert = require('node:assert');
const { JSDOM } = require('jsdom');
const { create, QUIET_MS } = require('../../src/enhanced/connection_watch.ts');

function setup() {
  const { window } = new JSDOM('<div id="connectionBanner" hidden><div><strong></strong><span></span></div><time></time></div>');
  let clock = 0;
  let timers = [];
  const setTimer = (run, delay) => { const one = { run, at: clock + delay }; timers.push(one); return one; };
  const clearTimer = one => { timers = timers.filter(other => other !== one); };
  const pass = ms => {
    const end = clock + ms;
    for (;;) {
      const next = timers.filter(one => one.at <= end).sort((a, b) => a.at - b.at)[0];
      if (!next) break;
      timers = timers.filter(one => one !== next);
      clock = next.at;
      next.run();
    }
    clock = end;
  };
  const watch = create({ document: window.document, now: () => clock, setTimer, clearTimer });
  return { box: window.document.getElementById('connectionBanner'), watch, pass };
}

test('a lost connection is counted down, then hidden once it is back', () => {
  const { box, watch, pass } = setup();
  watch.event({ type: 'connection', state: 'lost', seconds: 180 });
  assert.deepEqual([box.hidden, box.dataset.state, box.querySelector('time').textContent], [false, 'lost', '3:00']);
  pass(61_000);
  assert.equal(box.querySelector('time').textContent, '1:59');
  watch.event({ type: 'file-progress', received: 1 });
  assert.equal(watch.state(), 'lost');
  watch.event({ type: 'connection', state: 'back' });
  assert.deepEqual([box.dataset.state, box.querySelector('time').textContent], ['back', '']);
  pass(9_000);
  assert.equal(box.hidden, true);
});

test('a healthy transfer shows nothing, a quiet PS5 is only mentioned', () => {
  const { box, watch, pass } = setup();
  for (let index = 0; index < 20; index++) {
    watch.event({ type: 'file-progress', received: index });
    pass(QUIET_MS - 1_000);
    assert.equal(box.hidden, true);
  }
  watch.event({ type: 'file-progress', received: 20 });
  pass(QUIET_MS);
  assert.equal(box.dataset.state, 'quiet');
  watch.event({ type: 'file-progress', received: 21 });
  assert.equal(box.hidden, true);
  watch.event({ type: 'file-progress', complete: true });
  pass(QUIET_MS * 3);
  assert.equal(box.hidden, true, 'nothing is expected between two files');
});

test('pairing never shows it, and the end of a transfer closes it', () => {
  const { box, watch, pass } = setup();
  watch.event({ type: 'pairingStarted' });
  watch.event({ type: 'log', message: '[helper] waiting' });
  pass(QUIET_MS * 5);
  assert.equal(box.hidden, true);
  watch.event({ type: 'log', message: '[data] GFP5 chunk id=1 offset=0 bytes=10' });
  pass(QUIET_MS);
  assert.equal(box.hidden, false);
  watch.event({ type: 'error', message: 'x' });
  assert.equal(box.hidden, true);
  watch.event({ type: 'connection', state: 'lost', seconds: 180 });
  watch.event({ type: 'status', message: 'Transfer stopped.' });
  pass(200_000);
  assert.equal(box.hidden, true);
});

test('the banner speaks the language of the app', () => {
  const { window } = new JSDOM('<div id="connectionBanner" hidden><strong></strong><span></span><time></time></div>', { runScripts: 'outside-only' });
  window.GarlicI18n = { t: text => `FR ${text}` };
  window.eval(require('node:fs').readFileSync(require('node:path').join(__dirname, '../../dist/ui/enhanced/connection_watch.js'), 'utf8'));
  const watch = window.GarlicConnectionWatch.create();
  watch.event({ type: 'connection', state: 'lost', seconds: 180 });
  assert.equal(window.document.querySelector('strong').textContent, 'FR Connection lost');
  watch.close();
});
