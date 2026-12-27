// Readable activity log. Added by GarlicTransfer Enhanced.
//
// The backend writes technical lines ("[data] cmd=0xb5 sub=30 …", Python
// exception names, hex dumps). This module sorts every line into a level,
// rewrites the common ones as plain sentences and hides protocol details
// unless "Show technical details" is on. The original line is kept on each
// entry, so "Copy" still gives the full raw log for bug reports.
(function (root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.GarlicActivityLog = api;
})(typeof window === 'object' ? window : globalThis, function build(root) {
  const translate = (source, ...values) => {
    const t = root.GarlicI18n?.t;
    if (t) return t(source, ...values);
    return typeof source === 'string' ? source
      : source.reduce((text, part, index) => text + part + (index < values.length ? values[index] : ''), '');
  };

  // Prefixes of protocol and developer lines, hidden in the simple view.
  const TECHNICAL_PREFIXES = new Set([
    'data', 'cmd', 'ddp', 'ae', 'dt', 'compat', 'helper', 'worker', 'metadata', 'file', 'browser',
    'cleanup', 'discovery', 'local', 'power', 'done', 'tcp', 'privilege', 'pairing-helper',
  ]);
  const TECHNICAL_LINES = [
    /^Encrypted channel:/, /^Protocol version:/, /^Power request /, /^Automatic channel:/,
    /^Account registry value /, /^Reusing Data Transfer approval/, /^Data port not open yet/,
    /^IPv6 channel unavailable/, /^(?:Command|Data) channel (?:refused|failed) over IPv6/, /\b(?:cmd|sub|key|body)=/,
    /^[0-9a-f]{32,}$/i,
    // Addresses and caches of the key derivation, only useful in bug reports.
    /^deriving keys via /, /^using [0-9A-Fa-f.:[\]]+:\d+$/, /^cached console approval/,
  ];

  // Plain-language rewrites. Each rule gives a level and an English sentence
  // (translated through the interface catalogs).
  const RULES = [
    [/client rejected Data Transfer with result 0x11/i, 'error',
      () => translate('The PS5 refused the connection: the PSN account does not match a user on this PS5. Pair the PS5 again or check the account ID.')],
    [/client rejected Data Transfer with a hardware mismatch \(0x17\)/i, 'error',
      () => translate('The PS5 refused the connection (hardware ID). In Settings → Advanced connection settings, try Client hardware ID 1, 2 or 3.')],
    [/client rejected Data Transfer with result (0x[0-9a-f]+)/i, 'error',
      match => translate`The PS5 refused the connection (code ${match[1]}). Return the PS5 to its home screen and try again.`],
    [/The PS5 refused the saved pairing/i, 'warning',
      () => translate('The PS5 refused the saved pairing. It has been forgotten: pair the PS5 again.')],
    // GarlicTransfer Enhanced 0.5.0: GarlicSaves busy, not the PS5.
    [/GarlicSaves is not taking free jobs right now .*Trying again in (\d+) s; about (\d+) min left/i, 'warning',
      match => translate`GarlicSaves is not taking free jobs right now (free queue full or closed). Trying again in ${match[1]} s; about ${match[2]} min left. Keep the PS5 on the Data Transfer screen.`],
    [/GarlicSaves did not take the job within (\d+) minutes/i, 'error',
      match => translate`GarlicSaves did not take the job within ${match[1]} minutes: its free queue stayed full or closed. Try again later, or set a longer wait in Settings → Oracle.`],
    [/GarlicSaves: .* \(key oracle closed the connection without keys/i, 'error',
      () => translate('GarlicSaves stopped before sending the keys (overloaded or no worker in time). Nothing is wrong with your PS5: try again later.')],
    [/key oracle closed the connection without keys/i, 'error',
      () => translate('The key oracle closed the connection without sending keys. With your own jailbroken PS5 (Use remote oracle off), check that GarlicWorker runs on it at the local oracle IP, or turn Use remote oracle on in Settings → Oracle. With GarlicSaves, try again later.')],
    [/ended Data Transfer right after the power button step/i, 'error',
      () => translate('The PS5 ended Data Transfer right after the power button step. It usually shows "Can\'t transfer data." (NW-102264). Check the firewall and the network, and that the save is re-signed for the Account ID of this PS5 user.')],
    [/connection closed after \d+\/\d+ bytes/i, 'error',
      () => translate('The PS5 closed the connection. Return the PS5 to its home screen and try again.')],
    [/Selected console identity changed/i, 'error',
      () => translate('This PS5 changed (new system software or another console). Find PlayStations again, then pair it.')],
    [/HTOS returned a non-JSON response \((\d+)\)/i, 'error',
      match => translate`GarlicSaves is not answering correctly (error ${match[1]}). Try again in a few minutes.`],
    [/No volunteer worker finished the derivation/i, 'error',
      () => translate('No GarlicSaves worker was free in time. Try again later.')],
    [/GarlicSaves (job submission|job status|job result): (HTTP \d+|timeout|network error), retrying/i, 'warning',
      match => translate`GarlicSaves is busy (${match[2]}). Trying again…`],
    [/^\[summary\] (download|upload) done: (\d+) save\(s\), ([\d.]+ [KM]B) in (\d+) s(?: \((\d+) KB\/s\))?/, 'success',
      match => (match[1] === 'upload'
        ? translate`Upload finished: ${match[2]} save(s), ${match[3]} in ${match[4]} s.`
        : translate`Download finished: ${match[2]} save(s), ${match[3]} in ${match[4]} s.`)],
    [/^\[summary\] (download|upload) (error|stopped): (\d+) save\(s\)/, 'warning',
      match => translate`Transfer ended after ${match[3]} save(s). The lines above say why.`],
    [/^\[download\] Removed (\d+) unfinished file\(s\) of the stopped download\./, 'info',
      match => translate`Removed ${match[1]} unfinished file(s) of the stopped download.`],
    [/^\[discovery\] No PS5 answered the network-wide search/, 'info',
      () => translate('No PS5 answered the search of the whole network. Asking each address of this network…')],
    [/^\[discovery\] Found by asking each address/, 'warning',
      () => translate('PS5 found by asking each address: your router drops network-wide searches. It still works, only slower.')],
    [/^\[network\] Network repaired/, 'success',
      () => translate('Network repaired: Private network, a firewall rule for the PS5, and old or blocking rules removed.')],
    [/^\[python\] Missing on this PC: (.+?)\. Install with: (.+)$/, 'error',
      match => translate`Python is missing ${match[1]}. Install it with: ${match[2]}`],
    [/\[oracle\] Queue position (\d+) of (\d+), about (\d+) min left/i, 'info',
      match => translate`Waiting for a GarlicSaves worker: position ${match[1]} of ${match[2]}, about ${match[3]} min left.`],
    [/\[oracle\] Queue position (\d+) of (\d+)/i, 'info',
      match => translate`Waiting for a GarlicSaves worker: position ${match[1]} of ${match[2]}.`],
    [/^\[oracle\] using volunteer workers through /, 'info',
      () => translate('Keys come from GarlicSaves volunteer workers.')],
    [/^\[enhanced\] Imported .+ from GarlicTransfer\./, 'success',
      () => translate('Settings imported from GarlicTransfer. Authorize this installation in Settings to use GarlicSaves workers.')],
    [/^\[storage\] Removed ([\d.,]+) MB of temporary files left by an earlier session\./, 'success',
      match => translate`Removed ${match[1]} MB of temporary files left by an earlier session.`],
    [/^\[library\] Copied (\d+) files from GarlicTransfer/, 'progress',
      match => translate`Copying the GarlicTransfer saves: ${match[1]} files…`],
    [/^\[oracle\] still waiting for GarlicSaves/i, 'info',
      () => translate('Still waiting for GarlicSaves; keep the PS5 on the Data Transfer screen.')],
    [/\[oracle\] submitted PPR job/i, 'info',
      () => translate('Key request sent to GarlicSaves.')],
    [/\[worker\] PPR derivation complete/i, 'success',
      () => translate('Keys received from GarlicSaves.')],
    [/Sending DisconnectPS5/i, 'info',
      () => translate('Disconnecting from the PS5; it will restart.')],
    [/^\[tcp\] source listening on \d+; select (.+) on the PS5$/, 'info',
      match => translate`On the PS5, open Data Transfer and choose ${match[1]}.`],
    [/^\[progress\]/, 'progress', null],
  ];

  // What the transfer is doing, set by renderer.js from the transfer events.
  // Once the saves are sent (or Data Transfer is closed), the PS5 drops the
  // connection on purpose; those lines are then normal, not errors.
  const context: any = { closing: '' };
  const CLOSED_LINE = /\b(session ended|connection ended|connection closed after)\b/i;
  function setContext(patch: any = {}) {
    Object.assign(context, patch);
    if ('closing' in patch) context.closingShown = false;
  }
  function closingText() {
    return context.closing === 'upload'
      ? translate('The PS5 disconnected after receiving the saves. This is normal: it closes Data Transfer to finish.')
      : translate('The PS5 disconnected to close Data Transfer. This is normal: it restarts to finish.');
  }

  const SUCCESS = /\b(complete|completed|downloaded|saved|paired|imported|copied|ready|done)\b/i;
  const WARNING = /\b(could not|warning|retrying|skipped|unavailable|not found)\b/i;
  const ERROR = /^\s*(error|failed)\b|\b(Error|Exception):|\bfailed\b/i;

  // Function = Describe Line
  // Returns { level, text, technical } for one raw log line.
  function describe(raw) {
    const line = String(raw ?? '').replace(/\s+$/, '');
    if (context.closing && CLOSED_LINE.test(line)) {
      // One plain sentence for the first such line, the others as details.
      if (context.closingShown) return { level: 'detail', text: line, technical: true };
      context.closingShown = true;
      return { level: 'success', text: closingText(), technical: false };
    }
    for (const [pattern, level, rewrite] of RULES as any[]) {
      const match = pattern.exec(line);
      if (match) return { level, text: rewrite ? rewrite(match) : line.replace(/^\[progress\]\s*/, ''), technical: false };
    }
    const prefix = /^\[([a-z-]+)\]\s*/i.exec(line);
    const tag = prefix ? prefix[1].toLowerCase() : '';
    const body = prefix ? line.slice(prefix[0].length) : line;
    if (tag === 'error') return { level: 'error', text: backendText(cleanError(body)), technical: false };
    if (TECHNICAL_PREFIXES.has(tag) || TECHNICAL_LINES.some(pattern => pattern.test(body))) {
      return { level: 'detail', text: line, technical: true };
    }
    if (ERROR.test(body)) return { level: 'error', text: backendText(cleanError(body)), technical: false };
    if (WARNING.test(body)) return { level: 'warning', text: backendText(body), technical: false };
    if (SUCCESS.test(body)) return { level: 'success', text: backendText(body), technical: false };
    return { level: 'info', text: backendText(body), technical: false };
  }

  // Translated wording of backend texts (backend_text.js).
  function backendText(text) {
    return root.GarlicBackendText ? root.GarlicBackendText.text(text) : text;
  }

  // Python exception names mean nothing to most people.
  function cleanError(text) {
    return String(text).replace(/^(?:[A-Z][A-Za-z]*(?:Error|Exception)|SystemExit):\s*/, '');
  }

  function clock(date = new Date()) {
    return date.toTimeString().slice(0, 8);
  }

  // Paths, addresses and IDs go in their own spans, which Privacy mode blurs
  // (private_text.js); the rest of the line stays readable.
  function setText(element, text) {
    if (root.GarlicPrivateText) root.GarlicPrivateText.fill(element, text);
    else element.textContent = text;
  }

  const ICONS = { error: '✕', warning: '!', success: '✓', info: '•', detail: '·', progress: '↓', step: '›', section: '▸' };

  // Function = Make Entry
  function entry(document, raw, { now = new Date(), description }: any = {}) {
    const { level, text, technical } = description || describe(raw);
    const row = document.createElement('div');
    row.className = `log-entry log-${level}`;
    row.dataset.level = level;
    row.dataset.raw = String(raw ?? '');
    if (technical) row.dataset.technical = '1';
    const time = document.createElement('span');
    time.className = 'log-time';
    time.textContent = clock(now);
    const icon = document.createElement('span');
    icon.className = 'log-icon';
    icon.setAttribute('aria-hidden', 'true');
    icon.textContent = ICONS[level] || '•';
    const message = document.createElement('span');
    message.className = 'log-text';
    setText(message, text);
    row.append(time, icon, message);
    // Errors also keep their original wording, in smaller text.
    if (level === 'error' && !description && text !== cleanError(String(raw ?? '').replace(/^\[error\]\s*/, ''))) {
      const original = document.createElement('span');
      original.className = 'log-original';
      setText(original, String(raw ?? ''));
      row.append(original);
    }
    return row;
  }

  // Function = Append
  // Adds one line to a log container and keeps it scrolled to the end when
  // the reader was already at the end.
  function append(container, raw, options: any = {}) {
    if (!container) return null;
    const document = container.ownerDocument;
    const follow = container.scrollHeight - container.scrollTop - container.clientHeight <= 8;
    // Blank lines (a lone line end from the backend) are not shown.
    const lines = String(raw ?? '').split('\n').filter(line => line.trim());
    if (!lines.length) return null;
    let last = null;
    for (const line of lines) {
      last = entry(document, line, options);
      // The same error often arrives twice (the backend line, then the
      // error event): the copy stays under "Show technical details".
      if (last.dataset.level === 'error' && !last.dataset.technical && recentError(container, textOf(last))) last.dataset.technical = '1';
      container.append(last);
    }
    trim(container);
    if (follow) container.scrollTop = container.scrollHeight;
    if (last) onEntry(container, last);
    return last;
  }

  // Function = Recent Error
  // GarlicTransfer Enhanced 0.5.2: a visible error row with this text among
  // the last few rows, or null.
  const RECENT_ROWS = 8;
  function textOf(row) {
    return row.querySelector('.log-text')?.textContent || '';
  }
  function recentRows(container) {
    return [...container.querySelectorAll(':scope > .log-entry')].slice(-RECENT_ROWS);
  }
  function recentError(container, text) {
    if (!text) return null;
    return recentRows(container).find(row => row.dataset.level === 'error' && !row.dataset.technical && textOf(row) === text) || null;
  }

  // Function = Quiet Duplicates
  // A clearer line (an error code with what to do) replaces the plain error
  // rows just above it that say the same thing: they move under "Show
  // technical details" and stay in "Copy". Returns how many were moved.
  function quietDuplicates(container, texts) {
    if (!container) return 0;
    const wanted = new Set((Array.isArray(texts) ? texts : [texts]).filter(Boolean));
    let moved = 0;
    for (const row of recentRows(container)) {
      if (row.dataset.level !== 'error' || row.dataset.technical || !wanted.has(textOf(row))) continue;
      row.dataset.technical = '1';
      moved++;
    }
    return moved;
  }

  // Function = Append Step
  // Adds one transfer step written by the interface: `raw` is the English
  // text kept for "Copy", `text` the translated sentence shown.
  // `technical: true` keeps the row under "Show technical details".
  function appendStep(container, { raw, text, level = 'step', technical = false }) {
    if (!container) return null;
    const document = container.ownerDocument;
    const follow = container.scrollHeight - container.scrollTop - container.clientHeight <= 8;
    const row = entry(document, `[step] ${raw}`, { description: { level, text, technical: Boolean(technical) } });
    container.append(row);
    trim(container);
    if (follow) container.scrollTop = container.scrollHeight;
    onEntry(container, row);
    return row;
  }

  // Function = Section
  // A heading row that starts each transfer (download, upload, listing), so
  // a long log reads as one group per transfer. `raw` is kept for "Copy".
  function section(container, { raw, text }) {
    if (!container) return null;
    const document = container.ownerDocument;
    const follow = container.scrollHeight - container.scrollTop - container.clientHeight <= 8;
    const row = entry(document, `[section] ${raw}`, { description: { level: 'section', text, technical: false } });
    container.append(row);
    trim(container);
    if (follow) container.scrollTop = container.scrollHeight;
    onEntry(container, row);
    return row;
  }

  // Which rows each log filter keeps. Technical rows still follow "Show
  // technical details"; the search box hides rows whose text does not match.
  const FILTERS = {
    all: null,
    steps: new Set(['section', 'step', 'success', 'warning', 'error']),
    problems: new Set(['section', 'warning', 'error']),
    errors: new Set(['section', 'error']),
  };
  function matchesFilter(row, filter) {
    const levels = FILTERS[filter];
    return !levels || levels.has(row.dataset.level);
  }
  function matchesSearch(row, query) {
    const needle = String(query || '').trim().toLowerCase();
    if (!needle) return true;
    const shown = row.querySelector('.log-text')?.textContent || '';
    return shown.toLowerCase().includes(needle) || String(row.dataset.raw || '').toLowerCase().includes(needle);
  }
  // Function = Apply View
  // Marks every row (or one new row) hidden or shown for the filter and search.
  function applyView(container, { filter = 'all', query = '' }: any = {}, rows = container ? [...container.children] : []) {
    for (const row of rows) {
      const keep = row.dataset.level === 'section' ? !String(query || '').trim() || matchesSearch(row, query)
        : matchesFilter(row, filter) && matchesSearch(row, query);
      row.classList.toggle('log-filtered', !keep);
    }
  }

  // Function = Progress Entry
  // A row that the download progress code updates in place through
  // `node.data`. The display drops the "[progress]" tag; the raw text, kept
  // for "Copy", does not.
  function progressNode(container) {
    const document = container.ownerDocument;
    const row = entry(document, '[progress]');
    const text = document.createTextNode('');
    row.querySelector('.log-text').replaceChildren(text);
    container.append(row);
    let last = '';
    const node = {
      get data() { return last; },
      set data(value) {
        last = String(value);
        const raw = last.replace(/\n$/, '');
        row.dataset.raw = raw;
        text.data = raw.replace(/^\[progress\]\s*/, '');
      },
    };
    row.progressNode = node;
    return { node, update: () => {}, row };
  }

  // Keep the log light during long sessions.
  const MAX_ENTRIES = 2000;
  function trim(container) {
    while (container.childElementCount > MAX_ENTRIES) container.firstElementChild.remove();
  }

  // Function = Raw Text
  // Everything, technical lines included, as the backend wrote it.
  function rawText(container) {
    if (!container) return '';
    const rows = [...container.children];
    if (!rows.length) return container.textContent;
    return rows.map(row => `${row.querySelector('.log-time')?.textContent || ''} ${row.dataset.raw ?? row.textContent}`.trim()).join('\n') + '\n';
  }

  const listeners = new Set<(container: any, row: any) => void>();
  function onEntry(container, row) {
    for (const listener of listeners) {
      try { listener(container, row); } catch {}
    }
  }
  function subscribe(listener) {
    listeners.add(listener);
    return () => listeners.delete(listener);
  }

  return { describe, append, appendStep, quietDuplicates, section, applyView, matchesFilter, progressNode, rawText, subscribe, cleanError, setContext };
});
