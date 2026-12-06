// GarlicTransfer Enhanced: how busy GarlicSaves is (queue and workers online),
// from its public statistics, as the GarlicTransfer-iOS port shows them
// (GarlicSavesStatsDashboard.swift: GET /api/v1/stats). Read-only, no account.
const MAX_BYTES = 2 * 1024 * 1024;
const CACHE_MS = 60 * 1000;
const FRESH_MS = 10 * 60 * 1000;

// Function = Parse Stats
function parseStats(data, now = Date.now()) {
  const count = value => Number.isSafeInteger(value) && value >= 0;
  if (!data || typeof data !== 'object' || !count(data.queued) || !count(data.workers_online)) {
    throw new Error('GarlicSaves sent statistics this app does not understand.');
  }
  const timestamp = Number(data.timestamp);
  const updated = Number.isFinite(timestamp) && timestamp > 0 ? timestamp * 1000 : now;
  const age = now - updated;
  return {
    queued: data.queued,
    workersOnline: data.workers_online,
    onlineNow: count(data.online_now) ? data.online_now : null,
    successRate: typeof data.stats?.rate === 'string' && /^\d{1,3}(?:\.\d+)?%$/.test(data.stats.rate) ? data.stats.rate : '',
    updated: new Date(updated).toISOString(),
    fresh: age >= -60000 && age <= FRESH_MS,
    level: level(data.queued, data.workers_online),
  };
}

// Same rule as the iOS port (ServerLoadPolicy.congested): no worker, or at
// least half a job waiting per worker, is busy.
function level(queued, workers) {
  if (!workers) return 'down';
  return queued / workers >= 0.5 ? 'busy' : 'ok';
}

// Function = Status Reader
function createStatusReader({ fetchImpl, serverUrl = () => 'https://garlicsaves.com', now = () => Date.now() }) {
  let cached = null;
  let pending = null;
  async function read({ force = false } = {}) {
    if (!force && cached && now() - cached.at < CACHE_MS) return cached.value;
    if (pending) return pending;
    pending = (async () => {
      let base;
      try { base = new URL(serverUrl() || 'https://garlicsaves.com'); } catch { base = new URL('https://garlicsaves.com'); }
      if (base.protocol !== 'https:') base = new URL('https://garlicsaves.com');
      const url = new URL('/api/v1/stats', base.origin);
      const controller = new AbortController();
      const timer = setTimeout(() => controller.abort(), 15000);
      try {
        const response = await fetchImpl(url.href, { signal: controller.signal, headers: { Accept: 'application/json' } });
        if (!response.ok) throw new Error(`GarlicSaves statistics are not available (HTTP ${response.status}).`);
        const text = await response.text();
        if (text.length > MAX_BYTES) throw new Error('GarlicSaves sent statistics this app does not understand.');
        let data;
        try { data = JSON.parse(text); } catch { throw new Error('GarlicSaves sent statistics this app does not understand.'); }
        const value = parseStats(data, now());
        cached = { at: now(), value };
        return value;
      } finally {
        clearTimeout(timer);
      }
    })();
    try { return await pending; } finally { pending = null; }
  }
  return { read };
}

module.exports = { parseStats, level, createStatusReader };
