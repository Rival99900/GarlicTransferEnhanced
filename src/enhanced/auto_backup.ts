// Daily automatic backup (N2). Added by GarlicTransfer Enhanced 0.5.0.
//
// Off by default. When it is on and the selected PS5 answers on the network
// while the app is idle, "Back Up All Saves" runs by itself at most once a
// day. Before the new download replaces the Library copies, the main process
// keeps the current ones in "<saves folder>/Auto backups/<PS5>/<date>"
// (the last 3). A failed attempt is tried again after an hour at the soonest.
(function (root, factory) {
  const api = factory(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.GarlicAutoBackup = api;
})(typeof window !== 'undefined' ? window : globalThis, function (root) {
  'use strict';

  const ENABLED_KEY = 'gte.autoBackup';
  const STATE_KEY = 'gte.autoBackup.state';
  const DAY_MS = 24 * 60 * 60 * 1000;
  const RETRY_MS = 60 * 60 * 1000;

  function read(storage, key) {
    try { return storage?.getItem(key) ?? null; } catch { return null; }
  }
  function write(storage, key, value) {
    try { storage?.setItem(key, value); } catch { /* private window: not kept */ }
  }

  function enabled(storage = root.localStorage) {
    return read(storage, ENABLED_KEY) === '1';
  }

  function state(storage = root.localStorage) {
    try {
      const data = JSON.parse(read(storage, STATE_KEY) || '{}');
      return data && typeof data === 'object' && !Array.isArray(data) ? data : {};
    } catch {
      return {};
    }
  }

  // Function = Due
  // True when this PS5 had no successful backup for a day and no attempt in
  // the last hour.
  function due(hostId, now = Date.now(), storage = root.localStorage) {
    if (!hostId || !enabled(storage)) return false;
    const item = state(storage)[String(hostId).toUpperCase()] || {};
    return now - (Number(item.success) || 0) >= DAY_MS && now - (Number(item.attempt) || 0) >= RETRY_MS;
  }

  function mark(hostId, field, now = Date.now(), storage = root.localStorage) {
    const all = state(storage);
    const key = String(hostId).toUpperCase();
    all[key] = { ...all[key], [field]: now };
    write(storage, STATE_KEY, JSON.stringify(all));
  }

  // Function = Wire
  function wire(storage = root.localStorage) {
    const toggle = document.getElementById('autoBackupToggle');
    if (!toggle || toggle.dataset.wired) return false;
    toggle.dataset.wired = '1';
    toggle.checked = enabled(storage);
    toggle.addEventListener('change', () => write(storage, ENABLED_KEY, toggle.checked ? '1' : '0'));
    return true;
  }

  // Function = Keep Backups
  // The copies made before a save is edited, encrypted, re-signed or replaced:
  // one setting (keepBackups, on by default) that several pages show. Every
  // checkbox with data-keep-backups follows it.
  async function wireKeep(document = root.document, api = root.saveTransfer) {
    const boxes = () => [...document.querySelectorAll('input[data-keep-backups]')];
    const show = value => { for (const box of boxes()) box.checked = value; };
    for (const box of boxes().filter(one => !one.dataset.wired)) {
      box.dataset.wired = '1';
      box.addEventListener('change', async () => {
        const wanted = box.checked;
        show(wanted);
        try { await api.saveSettings({ ...await api.getSettings(), keepBackups: wanted }); } catch { show(!wanted); }
      });
    }
    try { show((await api.getSettings()).keepBackups !== false); } catch { show(true); }
  }

  return {
    enabled, due, wire, wireKeep, DAY_MS, RETRY_MS,
    started: (hostId, now, storage) => mark(hostId, 'attempt', now, storage),
    succeeded: (hostId, now, storage) => mark(hostId, 'success', now, storage),
  };
});
