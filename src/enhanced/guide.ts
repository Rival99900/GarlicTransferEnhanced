// Beginner guides. Added by GarlicTransfer Enhanced.
//
// - "Getting started" checklist on the Console page: each step turns green
//   when the app sees it done (GarlicSaves authorized, PS5 found, PS5 paired).
// - "No PS5 selected yet" notes on the Download and Upload pages.
// - Guide cards remember whether they were folded.
// - Buttons with data-guide-action move to the right page or control.
(function (root) {
  const document = root.document;
  if (!document) return;
  const byId = id => document.getElementById(id);
  const storage = {
    get(key) { try { return root.localStorage?.getItem(key); } catch { return null; } },
    set(key, value) { try { root.localStorage?.setItem(key, value); } catch {} },
    remove(key) { try { root.localStorage?.removeItem(key); } catch {} },
  };

  function show(page) {
    if (typeof root.showPage === 'function') root.showPage(page);
  }

  // Function = Focus Control
  function reveal(element) {
    if (!element) return;
    element.scrollIntoView?.({ block: 'center', behavior: 'smooth' });
    if (!element.disabled) element.focus?.({ preventScroll: true });
  }

  const ACTIONS = {
    authorize: () => { show('settings'); reveal(byId('authorizeDeviceBtn')); },
    find: () => { show('console'); const button = byId('discoverBtn'); if (button && !button.disabled) button.click(); },
    pair: () => { show('console'); reveal(selectedPairing()?.querySelector('button') || byId('consoleLocatorRows') || byId('pairingCard')); },
    download: () => show('download'),
    upload: () => show('upload'),
    console: () => show('console'),
    help: () => show('help'),
    report: () => root.garlicEnhanced?.openSupport('repository'),
    issues: () => root.garlicEnhanced?.openSupport('issues'),
    'show-start': () => {
      storage.remove('gte.guide.start.hidden');
      const guide = byId('startGuide');
      if (guide) guide.hidden = false;
      show('console');
    },
  };

  // Function = Guide Buttons
  function wireActions() {
    document.addEventListener('click', event => {
      const button = event.target.closest?.('[data-guide-action]');
      if (!button) return;
      const action = ACTIONS[button.dataset.guideAction];
      if (action) action();
    });
  }

  // Function = Remember Folded Guides
  function wireRememberedGuides() {
    for (const details of document.querySelectorAll<HTMLDetailsElement>('details[data-guide-remember][id]')) {
      const key = `gte.guide.${details.id}`;
      const saved = storage.get(key);
      if (saved === 'open') details.open = true;
      if (saved === 'closed') details.open = false;
      details.addEventListener('toggle', () => storage.set(key, details.open ? 'open' : 'closed'));
    }
  }

  // Function = Start Guide Visibility
  function wireStartGuide() {
    const guide = byId('startGuide');
    if (!guide) return;
    guide.hidden = storage.get('gte.guide.start.hidden') === '1';
    byId('startGuideHide')?.addEventListener('click', () => {
      storage.set('gte.guide.start.hidden', '1');
      guide.hidden = true;
    });
  }

  // Function = Read Progress
  // Reads the form fields the renderer already fills from the settings, so
  // the guide never asks the main process for anything itself.
  function progress() {
    const remote = byId('useRemoteOracle');
    const key = byId('workerKey');
    const oracle = byId('oracleHost');
    const authorize = remote ? (remote.checked ? Boolean(key?.value.trim()) : Boolean(oracle?.value.trim())) : false;
    const consoleChosen = Boolean(byId('consoleSelect')?.value);
    const paired = selectedPairing()?.dataset.pairing === 'paired';
    return { authorize, find: consoleChosen, pair: paired };
  }

  // Function = Selected Pairing
  // The pairing cell of the chosen PS5 in the console list (Pair / Re-Pair /
  // Paired, earthonion/GarlicTransfer#71).
  function selectedPairing() {
    const host = byId('consoleSelect')?.value;
    if (!host) return null;
    for (const button of document.querySelectorAll('#consoleLocatorRows .console-pair-button')) {
      if (button.dataset.host === host) return button.closest('.console-locator-pairing');
    }
    return null;
  }

  // Function = Refresh Guides
  function refresh() {
    const state = progress();
    let next = null;
    // Only what changed is written: an unchanged write still wakes every
    // MutationObserver of the page (Privacy mode, skins), many times a second
    // during a transfer.
    const steps = [...(byId('startGuide')?.querySelectorAll('[data-step]') || [])];
    for (const step of steps) {
      const name = step.dataset.step;
      const done = name === 'transfer' ? false : Boolean(state[name]);
      const value = done ? 'done' : 'todo';
      if (step.dataset.state !== value) step.dataset.state = value;
      if (!done && !next) next = step;
    }
    for (const step of steps) {
      if (step.classList.contains('next-step') !== (step === next)) step.classList.toggle('next-step', step === next);
    }
    for (const id of ['downloadNoConsole', 'uploadNoConsole']) {
      const note = byId(id);
      if (note && note.hidden !== state.find) note.hidden = state.find;
    }
    return state;
  }

  // Refresh after clicks, transfer events and changes to the console and
  // pairing controls. No polling timer: nothing keeps running in the
  // background (and jsdom-based tests can end).
  let pending = false;
  function soon() {
    if (pending) return;
    pending = true;
    Promise.resolve().then(() => {
      pending = false;
      refresh();
    });
  }

  function start() {
    wireActions();
    wireRememberedGuides();
    wireStartGuide();
    wireReplaceAssistant();
    document.addEventListener('click', soon);
    document.addEventListener('change', soon);
    // The status bar changes with every transfer event: watching it avoids a
    // second event subscription.
    if (typeof root.MutationObserver === 'function') {
      const observer = new root.MutationObserver(soon);
      for (const id of ['consoleSelect', 'consoleLocatorRows', 'sidebarConsoleName', 'status', 'settingsStatus', 'deviceAuthStatus']) {
        const element = byId(id);
        if (element) observer.observe(element, { attributes: true, childList: true, characterData: true, subtree: true });
      }
    }
    document.addEventListener('input', soon);
    refresh();
    // Once more after the renderer has filled the settings form.
    root.setTimeout?.(refresh, 1500);
  }

  // Function = Replace Assistant
  // Three guided steps; each step unlocks the next one.
  function wireReplaceAssistant() {
    const dialog = byId('replaceAssistant');
    const open = byId('openReplaceAssistantBtn');
    if (!dialog || !open) return false;
    const checks = [...dialog.querySelectorAll('[data-replace-check]')];
    const steps = [...dialog.querySelectorAll('[data-replace-step]')];
    const sync = () => {
      const backup = dialog.querySelector('[data-replace-check="backup"]').checked;
      const deleted = dialog.querySelector('[data-replace-check="delete"]').checked;
      const unlocked = { backup: true, delete: backup, upload: backup && deleted };
      const done = { backup, delete: deleted, upload: false };
      for (const step of steps) {
        const name = step.dataset.replaceStep;
        step.dataset.state = done[name] ? 'done' : unlocked[name] ? 'current' : 'locked';
        for (const control of step.querySelectorAll('button, input')) control.disabled = !unlocked[name];
      }
    };
    const close = () => { if (dialog.open) dialog.close(); };
    open.addEventListener('click', () => {
      for (const check of checks) check.checked = false;
      sync();
      if (typeof dialog.showModal === 'function') dialog.showModal();
      else dialog.setAttribute('open', '');
    });
    for (const check of checks) check.addEventListener('change', sync);
    byId('replaceAssistantClose')?.addEventListener('click', close);
    dialog.addEventListener('click', event => {
      const action = event.target.closest?.('[data-replace-action]')?.dataset.replaceAction;
      if (action === 'download') {
        close();
        show('download');
        const browse = byId('downloadBtn');
        if (browse && !browse.disabled) browse.click();
      }
      if (action === 'upload') {
        close();
        show('upload');
        const prepare = byId('uploadBtn');
        if (prepare && !prepare.disabled) prepare.click();
      }
    });
    sync();
    return true;
  }

  root.GarlicGuide = { refresh, actions: ACTIONS, wireReplaceAssistant };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start, { once: true });
  else start();
})(typeof window !== 'undefined' ? window : globalThis);
