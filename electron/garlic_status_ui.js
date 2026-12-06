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
    // Click: the statistics panel (like the GarlicTransfer-iOS dashboard),
    // read again every 30 seconds while it is open.
    const dialog = document.getElementById('garlicStatsDialog');
    const body = document.getElementById('garlicStatsBody');
    let good = null, panelTimer = null, panelLoading = false;
    const drawPanel = () => {
      if (!body || !root.GarlicStatsView) return;
      if (last && !last.error) good = last;
      root.GarlicStatsView.render(body, last, { t: uiText, language: document.documentElement.lang || 'en', previous: good, loading: panelLoading });
    };
    const refreshPanel = async () => {
      panelLoading = true; drawPanel();
      try { last = await api.garlicStatus(true); } catch (error) { last = { error: error.message }; }
      panelLoading = false;
      paint(); drawPanel();
    };
    const openPanel = () => {
      if (!dialog || typeof dialog.showModal !== 'function' || !body) { void refresh(true); return; }
      if (!dialog.open) dialog.showModal();
      drawPanel();
      void refreshPanel();
      clearInterval(panelTimer);
      panelTimer = setInterval(() => { if (dialog.open && !document.hidden) void refreshPanel(); }, 30000);
    };
    dialog?.addEventListener('close', () => { clearInterval(panelTimer); panelTimer = null; });
    document.getElementById('garlicStatsClose')?.addEventListener('click', () => dialog.close());
    document.getElementById('garlicStatsRefresh')?.addEventListener('click', () => { void refreshPanel(); });
    document.getElementById('garlicStatsSite')?.addEventListener('click', () => { void api.openGarlicStats?.(); });
    badge.addEventListener('click', openPanel);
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
