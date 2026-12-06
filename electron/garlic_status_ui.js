// GarlicSaves queue and volunteer workers online, in the sidebar, while
// GarlicSaves workers make the keys (electron/garlic_status.cjs reads them).
(function (root) {
  const uiText = root.GarlicI18n?.t || ((source, ...values) =>
    (Array.isArray(source) ? source.reduce((text, part, index) => text + part + (index < values.length ? values[index] : ''), '') : source));
  const STATUS_EVERY_MS = 3 * 60 * 1000;

  // Function = Status Text
  function garlicStatusText(status) {
    if (!status || status.error) return { level: 'unknown', text: uiText('Status unavailable') };
    if (status.level === 'down') return { level: 'down', text: uiText('No worker online right now') };
    if (status.level === 'busy') return { level: 'busy', text: uiText`Busy: ${status.queued} waiting, ${status.workersOnline} workers` };
    return { level: 'ok', text: uiText`${status.workersOnline} workers online, ${status.queued} waiting` };
  }

  // Function = Wire Status
  // Hidden while a jailbroken PS5 makes the keys. Click to read it again.
  function wireGarlicStatus(api = root.saveTransfer, { every = STATUS_EVERY_MS, setTimer = setInterval } = {}) {
    const document = root.document;
    const badge = document.getElementById('garlicStatus');
    const detail = document.getElementById('garlicStatusDetail');
    const workers = document.getElementById('useRemoteOracle');
    if (!api?.garlicStatus || !badge || !detail || badge.dataset.wired) return null;
    badge.dataset.wired = '1';
    let last = null;
    const paint = () => {
      const { level, text } = garlicStatusText(last);
      badge.dataset.level = level;
      detail.textContent = text;
      badge.classList.toggle('connected', level === 'ok');
    };
    const refresh = async (force = false) => {
      badge.hidden = workers ? !workers.checked : false;
      if (badge.hidden || (document.hidden && !force)) return last;
      try { last = await api.garlicStatus(force); } catch (error) { last = { error: error.message }; }
      paint();
      return last;
    };
    badge.addEventListener('click', () => { void refresh(true); });
    workers?.addEventListener('change', () => { void refresh(); });
    setTimer(() => { void refresh(); }, every);
    return { refresh };
  }

  root.GarlicStatusUi = { garlicStatusText, wireGarlicStatus };
  if (typeof module !== 'undefined' && module.exports) module.exports = root.GarlicStatusUi;
  if (root.document && root.saveTransfer?.garlicStatus) {
    const start = () => { const wired = wireGarlicStatus(); if (wired) setTimeout(() => { void wired.refresh(); }, 1500); };
    if (root.document.readyState === 'loading') root.document.addEventListener('DOMContentLoaded', start, { once: true });
    else start();
  }
})(typeof window !== 'undefined' ? window : globalThis);
