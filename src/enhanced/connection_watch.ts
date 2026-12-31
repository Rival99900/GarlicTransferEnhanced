// Connection lost during a transfer. Added by GarlicTransfer Enhanced 0.7.3.
//
// The core watches the network of this PC and says when it is lost ("connection"
// events). A banner then tells what to do, with the time that is left: the
// transfer goes on by itself when the network comes back, and stops after three
// minutes. A PS5 that sends nothing for a while in the middle of a file is only
// mentioned: the PS5 can be busy, and nothing is stopped for it.
(function (root, factory) {
  const api = factory(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.GarlicConnectionWatch = api;
})(typeof window !== 'undefined' ? window : globalThis, function (root) {
  'use strict';

  const t = (text, ...values) => (root.GarlicI18n?.t ? root.GarlicI18n.t(text, ...values) : typeof text === 'string' ? text : String.raw({ raw: text }, ...values));
  const QUIET_MS = 45_000;
  const BACK_MS = 8_000;
  const SENDING = /^\[data\] GFP5 chunk /;
  const SENT = /^\[data\] GFP5 file complete/;
  const OVER = new Set(['done', 'error', 'canceled', 'downloaded', 'ready', 'paired']);

  // Function = Create
  function create({ document = root.document, now = () => Date.now(), setTimer = root.setTimeout, clearTimer = root.clearTimeout } = {} as any) {
    const box = document.getElementById('connectionBanner');
    let state = '';
    let end = 0;
    let quiet = null;
    let next = null;

    function show(wanted, title, text) {
      state = wanted;
      box.hidden = !wanted;
      if (!wanted) return;
      box.dataset.state = wanted;
      box.querySelector('strong').textContent = title;
      box.querySelector('span').textContent = text;
    }

    function count() {
      clearTimer(next);
      if (state !== 'lost') return;
      const left = Math.max(0, Math.ceil((end - now()) / 1000));
      box.querySelector('time').textContent = `${Math.floor(left / 60)}:${String(left % 60).padStart(2, '0')}`;
      next = setTimer(count, 1000);
    }

    function close() {
      clearTimer(next);
      clearTimer(quiet);
      box.querySelector('time').textContent = '';
      show('', '', '');
    }

    // A file is on its way: something should come at least every now and then.
    function moving() {
      clearTimer(quiet);
      if (state === 'quiet') show('', '', '');
      quiet = setTimer(() => {
        if (state) return;
        show('quiet', t('The PS5 has not sent anything for a while'), t('Check that the PS5 is on and that its Wi-Fi or cable works. The transfer goes on by itself when it answers; nothing is lost if you wait.'));
      }, QUIET_MS);
    }

    // Function = Event
    function event(one) {
      if (!box) return;
      if (one.type === 'connection' && one.state === 'lost') {
        clearTimer(quiet);
        end = now() + one.seconds * 1000;
        show('lost', t('Connection lost'), t('This PC is no longer on the network. Put the Wi-Fi or the cable back: the transfer goes on by itself. After this time it stops, and the PS5 restarts by itself.'));
        count();
      } else if (one.type === 'connection') {
        close();
        show('back', t('Connected again'), t('The transfer goes on.'));
        next = setTimer(() => { if (state === 'back') close(); }, BACK_MS);
      } else if (OVER.has(one.type) || (one.type === 'status' && one.message === 'Transfer stopped.')) close();
      else if (state === 'lost') { /* nothing else counts until it is back */ }
      else if (one.type === 'file-progress') { if (one.complete) { clearTimer(quiet); if (state === 'quiet') show('', '', ''); } else moving(); }
      else if (one.type === 'log' && SENDING.test(one.message || '')) moving();
      else if (one.type === 'log' && SENT.test(one.message || '')) clearTimer(quiet);
    }

    return { event, close, state: () => state };
  }

  return { create, QUIET_MS };
});
