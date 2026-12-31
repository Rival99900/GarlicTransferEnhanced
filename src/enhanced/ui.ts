// Settings additions of GarlicTransfer Enhanced: support links and the
// "based on GarlicTransfer" line. Kept out of renderer.js so upstream
// updates merge cleanly.
(function (root) {
  const document: any = root.document;
  const uiText = root.GarlicI18n?.t || ((source, ...values) =>
    typeof source === 'string' ? source : source.reduce((text, part, index) => text + part + (index < values.length ? values[index] : ''), ''));

  // Function = Support Button
  function supportButton(link, open) {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'support-link';
    button.dataset.supportId = link.id;
    const label = document.createElement('strong');
    label.textContent = uiText(link.label);
    const detail = document.createElement('small');
    detail.textContent = link.id === 'repository' ? link.detail : uiText(link.detail);
    button.append(label, detail);
    button.addEventListener('click', () => open(link.id, button));
    return button;
  }

  // Function = Render Support Card
  async function renderSupport(api = root.garlicEnhanced) {
    const list = document.getElementById('supportLinks');
    const about = document.getElementById('aboutLine');
    const status = document.getElementById('supportStatus');
    if (!api || !list || !about) return false;
    const open = async (id, button) => {
      button.disabled = true;
      if (status) status.textContent = '';
      try {
        await api.openSupport(id);
      } catch (error) {
        if (status) status.textContent = uiText`Could not open the link: ${error.message}`;
      } finally {
        button.disabled = false;
      }
    };
    const [links, info] = await Promise.all([api.supportLinks(), api.about()]);
    list.replaceChildren(...links.map(link => supportButton(link, open)));
    about.textContent = uiText`${info.displayName} ${info.version}, based on GarlicTransfer ${info.upstreamVersion} by earthonion (${info.upstreamRepository}). Enhanced versions follow GarlicTransfer's numbering and stay above its latest release.`;
    return true;
  }

  // Function = Forget Saved Pairings
  // In-app confirmation (app_dialog.js); the native message box is the fallback.
  function appConfirm(message, options?) {
    return root.GarlicDialog?.supported() ? root.GarlicDialog.confirm(message, options) : root.saveTransfer?.confirm(message);
  }

  function wireForgetPairings(api = root.garlicEnhanced, confirm = appConfirm) {
    const button = document.getElementById('forgetPairingsBtn');
    const status = document.getElementById('forgetPairingsStatus');
    if (!api || !button || button.dataset.wired) return false;
    button.dataset.wired = '1';
    button.addEventListener('click', async () => {
      if (!await confirm(uiText('Forget every saved PS5 pairing? You will pair your PS5 again before the next transfer.'), { danger: true, confirmLabel: uiText('Forget pairings') })) return;
      button.disabled = true;
      try {
        const { forgotten } = await api.forgetPairings();
        if (status) status.textContent = uiText`Saved pairings forgotten: ${forgotten}.`;
        await root.refreshPairingStatus?.();
      } catch (error) {
        if (status) status.textContent = uiText`Could not forget the pairings: ${error.message}`;
      } finally {
        button.disabled = false;
      }
    });
    return true;
  }

  // Function = Announce Priority
  // Tells the GarlicSaves statistics panel the Priority Queue status, read by
  // the Settings card or by the panel itself.
  function announcePriority(status) {
    document.dispatchEvent(new root.CustomEvent('garlic-priority', { detail: status || null }));
  }

  // Function = Priority Queue
  // Settings → GarlicSaves Priority Queue (priority_queue_view.js). The status
  // is read when Settings opens (at most once a minute) and after each
  // GarlicSaves window closes.
  function wirePriority(api = root.garlicEnhanced) {
    const card = document.getElementById('priorityCard');
    if (!card || !api?.priorityStatus || !root.GarlicPriorityView) return null;
    const control = root.GarlicPriorityView.wire(card, api, { t: uiText, onStatus: status => announcePriority(status) });
    if (!control) return null;
    const page = document.getElementById('settingsPage');
    let last = 0;
    const maybe = () => {
      if (page?.hidden || Date.now() - last < 60000) return;
      last = Date.now();
      void control.refresh();
    };
    if (page && root.MutationObserver) new root.MutationObserver(maybe).observe(page, { attributes: true, attributeFilter: ['hidden'] });
    document.getElementById('authorizedUser')?.addEventListener('change', () => { last = 0; maybe(); });
    maybe();
    return control;
  }

  // Function = Readable Size
  function readableSize(bytes) {
    if (root.GarlicSize) return root.GarlicSize.format(bytes);
    const units = ['B', 'KB', 'MB', 'GB'];
    let value = Number(bytes) || 0;
    let unit = 0;
    while (value >= 1024 && unit < units.length - 1) {
      value /= 1024;
      unit++;
    }
    return `${value.toFixed(unit ? 1 : 0)} ${units[unit]}`;
  }

  // Function = Official Library Offer
  // Shown on the Library page when Documents/GarlicTransfer has saves.
  async function wireLegacyLibrary(api = root.garlicEnhanced, confirm = appConfirm) {
    const card = document.getElementById('legacyLibraryOffer');
    if (!api?.libraryMigration || !card) return false;
    const text = document.getElementById('legacyLibraryText');
    const status = document.getElementById('legacyLibraryStatus');
    const buttons = ['legacyLibraryCopyBtn', 'legacyLibraryUseBtn', 'legacyLibraryDismissBtn'].map(id => document.getElementById(id));
    const [copy, use, dismiss] = buttons;
    const offer = await api.libraryMigration();
    card.hidden = !offer.available;
    if (!offer.available) return false;
    text.textContent = uiText`GarlicTransfer Enhanced keeps its saves in ${offer.currentRoot}. Your GarlicTransfer library in ${offer.legacyRoot} has ${offer.files} files (${readableSize(offer.bytes)}). Copy them here to see them in this Library. The originals stay where they are.`;
    const run = async (action) => {
      buttons.forEach(button => { button.disabled = true; });
      try {
        await action();
      } catch (error) {
        status.textContent = uiText`Could not finish: ${error.message}`;
      } finally {
        buttons.forEach(button => { button.disabled = false; });
      }
    };
    copy.addEventListener('click', () => run(async () => {
      status.textContent = uiText('Copying your saves… This can take a moment.');
      const result = await api.copyLegacyLibrary();
      status.textContent = uiText`Done: ${result.copied} files copied, ${result.skipped} already here.`;
      card.hidden = true;
      document.getElementById('refreshMySavesBtn')?.click();
    }));
    use.addEventListener('click', () => run(async () => {
      if (!await confirm(uiText`Use ${offer.legacyRoot} as the save storage folder? GarlicTransfer and GarlicTransfer Enhanced will then share the same saves.`)) return;
      await api.useLegacyLibrary();
      root.location.reload();
    }));
    dismiss.addEventListener('click', () => run(async () => {
      await api.dismissLegacyLibrary();
      card.hidden = true;
    }));
    return true;
  }

  // Function = Activity Log Tools
  // "Show technical details" (remembered), "Clear", the latest message shown
  // on the collapsed bar, and opening the log when an error arrives.
  function wireActivityLog(log = root.GarlicActivityLog) {
    const dock = document.getElementById('logDock');
    const details = document.getElementById('logDetails');
    const clear = document.getElementById('logClearBtn');
    const latest = document.getElementById('logLatest');
    const main = document.getElementById('log');
    if (!dock || !details || !log || dock.dataset.wired) return false;
    dock.dataset.wired = '1';
    // The latest-line summary stops before the tools, whatever their language.
    const tools: any = dock.querySelector('.log-tools');
    const fitTools = () => { if (tools?.offsetWidth) dock.style.setProperty('--log-tools-width', `${tools.offsetWidth}px`); };
    fitTools();
    if (tools && typeof root.ResizeObserver === 'function') new root.ResizeObserver(fitTools).observe(tools);
    let saved = false;
    try { saved = root.localStorage?.getItem('gte.log.details') === '1'; } catch {}
    details.checked = saved;
    document.body.classList.toggle('log-show-details', saved);
    details.addEventListener('change', () => {
      document.body.classList.toggle('log-show-details', details.checked);
      try { root.localStorage?.setItem('gte.log.details', details.checked ? '1' : '0'); } catch {}
    });
    // Filter (remembered) and search.
    const filter = document.getElementById('logFilter');
    const search = document.getElementById('logSearch');
    const view = () => ({ filter: filter?.value || 'all', query: search?.value || '' });
    if (filter) {
      let savedFilter = 'all';
      try { savedFilter = root.localStorage?.getItem('gte.log.filter') || 'all'; } catch {}
      if ([...filter.options].some(option => option.value === savedFilter)) filter.value = savedFilter;
      filter.addEventListener('change', () => {
        try { root.localStorage?.setItem('gte.log.filter', filter.value); } catch {}
        log.applyView?.(main, view());
      });
    }
    search?.addEventListener('input', () => log.applyView?.(main, view()));
    search?.addEventListener('keydown', event => {
      if (event.key !== 'Escape' || !search.value) return;
      event.stopPropagation();
      search.value = '';
      log.applyView?.(main, view());
    });
    log.applyView?.(main, view());
    clear?.addEventListener('click', () => {
      main.replaceChildren();
      if (latest) {
        latest.textContent = '';
        delete latest.dataset.level;
      }
    });
    log.subscribe((container, row) => {
      if (container === main) log.applyView?.(main, view(), [row]);
      if (container !== main || row.dataset.technical) return;
      if (latest) {
        // A copy of the row's text, private spans included (Privacy mode).
        const text = row.querySelector('.log-text');
        latest.replaceChildren(...(text ? [...text.childNodes].map(node => node.cloneNode(true)) : []));
        latest.dataset.level = row.dataset.level;
      }
      if (row.dataset.level === 'error') dock.classList.add('expanded');
    });
    return true;
  }

  // Function = Menu Placement
  // A "More ▾" menu near the right edge used to open past the window and
  // make the page scroll sideways. Open it toward the left (or upward) when
  // it does not fit.
  function placeMenu(menu) {
    if (!menu || menu.hidden) return;
    menu.classList.remove('align-end', 'open-up');
    const view = menu.ownerDocument.defaultView;
    const frame = menu.closest('.page-scroll, dialog')?.getBoundingClientRect()
      || { left: 0, right: view.innerWidth, top: 0, bottom: view.innerHeight };
    let box = menu.getBoundingClientRect();
    if (box.right > Math.min(frame.right, view.innerWidth) - 4) menu.classList.add('align-end');
    box = menu.getBoundingClientRect();
    const trigger = menu.parentElement?.getBoundingClientRect();
    if (box.bottom > Math.min(frame.bottom, view.innerHeight) - 4 && trigger && trigger.top - box.height > frame.top) {
      menu.classList.add('open-up');
    }
  }

  function wireMenuPlacement() {
    if (!document?.body || typeof root.MutationObserver !== 'function') return false;
    const observer = new root.MutationObserver(records => {
      for (const record of records) {
        const menu = record.target as Element;
        if (menu.classList?.contains('dropdown-content')) placeMenu(menu);
      }
    });
    observer.observe(document.body, { subtree: true, attributes: true, attributeFilter: ['hidden'] });
    return true;
  }

  // Function = Temporary Files
  // Settings → Temporary files: space used, and a button that removes what
  // earlier runs left (enhanced/temp_session.cjs).
  function wireTempFiles(api = root.saveTransfer) {
    const button = document.getElementById('tempCleanBtn');
    const status = document.getElementById('tempUsage');
    if (!api?.tempUsage || !button || !status || button.dataset.wired) return false;
    button.dataset.wired = '1';
    const show = async () => {
      try {
        const usage = await api.tempUsage();
        status.textContent = usage.leftovers
          ? uiText`This session uses ${readableSize(usage.session)}. Earlier sessions left ${readableSize(usage.leftovers)}.`
          : uiText`This session uses ${readableSize(usage.session)}. Nothing was left by earlier sessions.`;
        button.disabled = !usage.leftovers;
      } catch {
        status.textContent = '';
      }
    };
    button.addEventListener('click', async () => {
      button.disabled = true;
      try {
        const { bytes } = await api.cleanTemp();
        await show();
        status.textContent = uiText`Removed ${readableSize(bytes)} of temporary files.`;
      } catch (error) {
        status.textContent = root.GarlicBackendText?.clean(error.message) || error.message;
        button.disabled = false;
      }
    });
    // Refreshed each time Settings opens.
    document.querySelector('[data-page="settings"]')?.addEventListener('click', () => { void show(); });
    void show();
    return true;
  }

  // Function = History Entry
  // One finished transfer: kind, outcome, date, count, size, time and names.
  const HISTORY_TITLES = {
    'download:done': () => uiText('Download'),
    'upload:done': () => uiText('Upload'),
    'download:error': () => uiText('Download failed'),
    'upload:error': () => uiText('Upload failed'),
    'download:stopped': () => uiText('Download stopped'),
    'upload:stopped': () => uiText('Upload stopped'),
  };
  function duration(seconds) {
    const value = Math.max(0, Math.round(Number(seconds) || 0));
    if (value < 60) return uiText`${value} s`;
    const minutes = Math.floor(value / 60);
    if (minutes < 60) return uiText`${minutes} min ${value % 60} s`;
    return uiText`${Math.floor(minutes / 60)} h ${minutes % 60} min`;
  }
  function historyItem(entry, language = document.documentElement.lang || 'en') {
    const item = document.createElement('li');
    item.className = 'history-item';
    item.dataset.kind = entry.kind === 'upload' ? 'upload' : 'download';
    item.dataset.outcome = ['done', 'error', 'stopped'].includes(entry.outcome) ? entry.outcome : 'done';
    const head = document.createElement('div');
    head.className = 'history-head';
    const title = document.createElement('strong');
    title.textContent = HISTORY_TITLES[`${item.dataset.kind}:${item.dataset.outcome}`]();
    const when = document.createElement('time');
    const date = new Date(entry.finished || entry.started || 0);
    if (!Number.isNaN(date.getTime())) {
      when.dateTime = date.toISOString();
      try {
        when.textContent = date.toLocaleString(language, { dateStyle: 'medium', timeStyle: 'short' });
      } catch {
        when.textContent = date.toLocaleString();
      }
    }
    head.append(title, when);
    const facts = document.createElement('p');
    facts.className = 'history-facts';
    const parts = [];
    // PS5 name and PS5 user, blurred by Privacy mode like the other names.
    const where = [entry.consoleName, entry.userName].filter(Boolean).join(' · ');
    parts.push(uiText`${Number(entry.count) || 0} save(s)`);
    if (Number(entry.bytes) > 0) parts.push(readableSize(entry.bytes));
    parts.push(duration(entry.seconds));
    facts.textContent = parts.join(' · ');
    item.append(head, facts);
    if (where) {
      const place = document.createElement('p');
      place.className = 'history-place';
      place.dataset.youtubePrivate = '';
      place.textContent = where;
      item.append(place);
    }
    const names = Array.isArray(entry.names) ? entry.names.filter(Boolean) : [];
    if (names.length) {
      const list = document.createElement('p');
      list.className = 'history-names';
      const shown = names.slice(0, 5).join(', ');
      list.textContent = names.length > 5 ? uiText`${shown} and ${names.length - 5} more` : shown;
      item.append(list);
    }
    // 0.5.5 (A8): the Library notes of these games, kept on this PC only.
    const titles = names.map(name => String(name).match(/\b(?:PPSA|CUSA)\d{5}\b/i)?.[0]).filter(Boolean);
    const notes = root.GarlicSaveNotes?.forTitles?.(titles) || [];
    if (notes.length) {
      const line = document.createElement('p');
      line.className = 'history-notes';
      line.textContent = notes.slice(0, 3).map(item => `${item.title}: ${item.note}`).join(' · ');
      item.append(line);
    }
    if (item.dataset.outcome !== 'done' && entry.message) {
      const reason = document.createElement('p');
      reason.className = 'history-reason';
      // GarlicTransfer Enhanced 0.5.0: a known error shows a plain title in
      // the interface language; the English message stays as a tooltip.
      const known = root.GarlicErrorCatalog?.classify?.(entry.message);
      if (known) reason.title = entry.message;
      const message = known ? uiText(known.title)
        : root.GarlicBackendText?.text?.(entry.message) || uiText(entry.message);
      if (root.GarlicPrivateText) root.GarlicPrivateText.fill(reason, message);
      else reason.textContent = message;
      item.append(reason);
    }
    // Redo: download the same saves again, or send the same Library saves.
    const redoable = item.dataset.kind === 'download' ? names.length > 0
      : Array.isArray(entry.redo?.entryIds) && entry.redo.entryIds.length > 0;
    if (redoable && typeof root.redoTransfer === 'function') {
      const redo = document.createElement('button');
      redo.type = 'button';
      redo.className = 'history-redo';
      redo.textContent = item.dataset.kind === 'download' ? uiText('Download these saves again') : uiText('Send these saves again');
      redo.addEventListener('click', () => { void root.redoTransfer(entry); });
      item.append(redo);
    }
    item.dataset.search = [...names, ...notes.map(note => note.note), entry.consoleName, entry.userName].filter(Boolean).join(' ').toLowerCase();
    return item;
  }

  // Function = History Queue
  // 0.5.5 (A4): "Upload queue · 3 saves: 2 sent, 1 failed", then its transfers.
  function historyQueueItem(group) {
    const item = document.createElement('li');
    item.className = 'history-item history-queue';
    item.dataset.kind = 'upload';
    const sent = group.entries.filter(entry => entry.outcome === 'done').length;
    item.dataset.outcome = sent === group.entries.length ? 'done' : 'error';
    const head = document.createElement('div');
    head.className = 'history-head';
    const title = document.createElement('strong');
    const size = Math.max(group.queue.size, group.entries.length);
    title.textContent = uiText`Upload queue · ${size} saves`;
    const facts = document.createElement('span');
    facts.className = 'history-queue-facts';
    facts.textContent = uiText`${sent} sent, ${group.entries.length - sent} failed`;
    head.append(title, facts);
    const inner = document.createElement('ol');
    inner.className = 'history-queue-list';
    const children = group.entries.map(entry => historyItem(entry));
    inner.append(...children);
    item.append(head, inner);
    item.dataset.search = children.map(child => child.dataset.search || '').join(' ');
    return item;
  }

  // Function = History Filter
  // Text (game, PS5 or user name) and kind; returns how many items show.
  function filterHistory(list, { query = '', kind = 'all' }: any = {}) {
    const needle = String(query).trim().toLowerCase();
    let shown = 0;
    for (const item of list.children) {
      const keep = (kind === 'all' || item.dataset.kind === kind) && (!needle || (item.dataset.search || '').includes(needle));
      item.hidden = !keep;
      if (keep) shown++;
    }
    return shown;
  }

  // Function = History Page
  // Function = History Statistics
  // GarlicTransfer Enhanced 0.5.0: totals of the transfer history and its most
  // frequent errors, by error code (error_catalog.js) when one is known.
  function historyStats(entries, catalog = root.GarlicErrorCatalog) {
    const finished = entries.filter(entry => ['done', 'error'].includes(entry.outcome));
    const done = entries.filter(entry => entry.outcome === 'done');
    const errors = new Map();
    for (const entry of entries) {
      if (entry.outcome !== 'error') continue;
      const known = catalog?.classify?.(entry.message);
      // 0.5.1: an unknown message is cut at 110 characters with "…", and
      // the whole message stays in the tooltip (as on the upstream page).
      const message = String(entry.message || uiText('Unknown error'));
      const key = known ? known.code : message.length > 110 ? `${message.slice(0, 109).trimEnd()}…` : message;
      const item = errors.get(key) || { code: known?.code || '', title: known ? uiText(known.title) : key, full: known ? '' : message, count: 0 };
      item.count++;
      errors.set(key, item);
    }
    return {
      transfers: entries.length,
      saves: done.reduce((sum, entry) => sum + (Number(entry.count) || 0), 0),
      bytes: done.reduce((sum, entry) => sum + (Number(entry.bytes) || 0), 0),
      success: finished.length ? Math.round(done.length * 100 / finished.length) : 0,
      errors: [...errors.values()].sort((a, b) => b.count - a.count).slice(0, 3),
    };
  }

  function renderHistoryStats(entries) {
    const box = document.getElementById('historyStats');
    if (!box) return;
    box.hidden = entries.length === 0;
    const stats = historyStats(entries);
    const set = (id, text) => { const node = document.getElementById(id); if (node) node.textContent = text; };
    set('historyStatTransfers', String(stats.transfers));
    set('historyStatSize', readableSize(stats.bytes));
    set('historyStatSuccess', `${stats.success} %`);
    set('historyStatSaves', String(stats.saves));
    const errorBox = document.getElementById('historyStatErrors');
    const list = document.getElementById('historyStatErrorList');
    if (!errorBox || !list) return;
    errorBox.hidden = stats.errors.length === 0;
    list.replaceChildren(...stats.errors.map(error => {
      const item = document.createElement('li');
      item.textContent = `${error.title} (${error.count})`;
      if (error.full && error.full !== error.title) item.title = error.full;
      return item;
    }));
  }

  function wireHistory(api = root.garlicEnhanced, confirm = appConfirm) {
    const list = document.getElementById('historyList');
    const empty = document.getElementById('historyEmpty');
    const summary = document.getElementById('historySummary');
    const clear = document.getElementById('historyClearBtn');
    if (!api?.history || !list || list.dataset.wired) return false;
    list.dataset.wired = '1';
    const search = document.getElementById('historySearch');
    const kind = document.getElementById('historyKind');
    const noMatch = document.getElementById('historyNoMatch');
    const applyFilter = () => {
      const shown = filterHistory(list, { query: search?.value || '', kind: kind?.value || 'all' });
      if (noMatch) noMatch.hidden = shown > 0 || list.childElementCount === 0;
    };
    search?.addEventListener('input', applyFilter);
    kind?.addEventListener('change', applyFilter);
    const render = entries => {
      // 0.5.5 (A4): the transfers of an upload queue under one item.
      const grouped = root.GarlicUploadQueue ? root.GarlicUploadQueue.groupHistory(entries) : entries;
      list.replaceChildren(...grouped.map(item => (item.queue ? historyQueueItem(item) : historyItem(item))));
      empty.hidden = entries.length > 0;
      clear.disabled = entries.length === 0;
      const saves = entries.filter(entry => entry.outcome === 'done').reduce((sum, entry) => sum + (Number(entry.count) || 0), 0);
      summary.textContent = entries.length ? uiText`${entries.length} transfer(s), ${saves} save(s) moved.` : '';
      renderHistoryStats(entries);
      applyFilter();
    };
    const show = async () => {
      try {
        render(await api.history());
      } catch {
        render([]);
      }
    };
    clear.addEventListener('click', async () => {
      if (!await confirm(uiText('Clear the transfer history? Your saves are not touched.'), { danger: true, confirmLabel: uiText('Clear history') })) return;
      render(await api.clearHistory());
    });
    document.querySelector('[data-page="history"]')?.addEventListener('click', () => { void show(); });
    // A transfer that ends while the page is open shows up at once.
    root.saveTransfer?.onEvent?.(event => {
      if (!['done', 'error', 'status'].includes(event?.type)) return;
      if (!document.getElementById('historyPage')?.hidden) setTimeout(() => { void show(); }, 300);
    });
    void show();
    return true;
  }

  // Function = Save Editor
  // GarlicTransfer Enhanced 0.6.0: the Save Editor page (save_editor_page.js),
  // loaded the first time it is opened.
  function wireSaveEditor(api = root.saveEditors, document = root.document) {
    const body = document?.getElementById('saveEditorBody');
    const factory = root.GarlicSaveEditorPage;
    if (!body || !api || !factory) return null;
    const busy = document.getElementById('saveEditorBusy');
    const busyText = document.getElementById('saveEditorBusyText');
    const page = factory.createPage({
      document,
      container: body,
      api: { ...api, openLink: url => root.garlicEnhanced?.openLink?.(url), openSupport: id => root.garlicEnhanced?.openSupport?.(id) },
      actions: root.GarlicUiActions,
      onDrawn: () => { void root.GarlicAutoBackup?.wireKeep?.(document); },
      onBusy(on, text = '') {
        if (on) busyText.textContent = text;
        else if (text) busyText.textContent = text;
        busy.hidden = !on && !text;
        busy.classList.toggle('se-busy-error', !on && Boolean(text));
        body.toggleAttribute('inert', on);
      },
    });
    let loaded = false;
    document.querySelector('[data-page="saveEditor"]')?.addEventListener('click', () => {
      if (!busy.classList.contains('se-busy-error')) busy.hidden = true;
      if (loaded) return;
      loaded = true;
      void page.load();
    });
    // A save that was just downloaded, deleted or replaced: the page shows it by itself.
    document.addEventListener('garlic-library-changed', () => { if (loaded) void page.refreshSaves(); });
    return page;
  }

  // Function = Bug Report
  // Help → Report a problem: what the player was doing and what happened, the
  // activity log and the last transfers (each can be left out). Names the
  // interface knows are hidden here; the main process hides paths, addresses
  // and IDs again.
  const REPORT_AREAS = new Set(['download', 'upload', 'pairing', 'library', 'saveEditor', 'garlicsaves', 'other']);
  function reportDetails() {
    const value = id => document.getElementById(id);
    const area = value('reportArea')?.value;
    const hide = text => (root.GarlicPrivateText ? root.GarlicPrivateText.redact(text) : text);
    const container = value('log');
    // The last error lines of the log, so they are at the top of report.txt.
    const errors = container ? [...container.querySelectorAll('[data-level="error"]')].slice(-10)
      .map(row => hide((row.textContent || '').replace(/\s+/g, ' ').trim()).slice(0, 400)).filter(Boolean) : [];
    return {
      area: REPORT_AREAS.has(area) ? area : 'other',
      text: hide(String(value('reportText')?.value || '').trim()).slice(0, 4000),
      includeLog: value('reportIncludeLog') ? value('reportIncludeLog').checked : true,
      includeHistory: value('reportIncludeHistory') ? value('reportIncludeHistory').checked : true,
      errors,
      tester: testerMode(),
    };
  }

  // localStorage throws in a page without an origin (tests): no storage then.
  function safeStorage() {
    try { return root.localStorage; } catch { return null; }
  }

  // Function = Tester Mode
  // 0.5.5 (A9): Help → Tester mode turns on the technical details of the
  // log, adds the platform and the kind of install to the bug report and
  // shows the tester sheet. Kept on this PC (gte.testerMode).
  const TESTER_SHEET = 'https://github.com/Rival99900/GarlicTransferEnhanced/blob/main/tests/TESTING-COMMUNITY.md';
  function testerMode(storage?) {
    try { return (storage || root.localStorage)?.getItem('gte.testerMode') === '1'; } catch { return false; }
  }
  function wireTesterMode(api = root.garlicEnhanced, storage = safeStorage()) {
    const toggle = document.getElementById('testerMode');
    const sheet = document.getElementById('testerSheetBtn');
    if (!toggle || toggle.dataset.wired) return false;
    toggle.dataset.wired = '1';
    const apply = on => {
      document.body.dataset.tester = on ? 'on' : '';
      if (sheet) sheet.hidden = !on;
      const details = document.getElementById('logDetails');
      if (on && details && !details.checked) {
        details.checked = true;
        details.dispatchEvent(new Event('change'));
      }
    };
    toggle.checked = testerMode(storage);
    apply(toggle.checked);
    toggle.addEventListener('change', () => {
      try { storage?.setItem('gte.testerMode', toggle.checked ? '1' : '0'); } catch { /* private window: not kept */ }
      apply(toggle.checked);
    });
    sheet?.addEventListener('click', () => { void api?.openLink?.(TESTER_SHEET); });
    return true;
  }

  // Function = ChromeOS Notice
  // 0.5.5 (A10): Linux on a Chromebook runs behind ChromeOS's own network
  // (100.115.92.x), so the PS5 cannot reach the app. Said at once on the
  // Console page, with the Android app as the way out.
  const ANDROID_RELEASES = 'https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest';
  async function wireChromeOsNotice(api = root.garlicEnhanced, storage = safeStorage()) {
    const card = document.getElementById('chromeOsNotice');
    if (!card || card.dataset.wired || !api?.platformInfo) return false;
    card.dataset.wired = '1';
    let info = null;
    try { info = await api.platformInfo(); } catch { info = null; }
    let hidden = false;
    try { hidden = storage?.getItem('gte.chromeOsNoticeHidden') === '1'; } catch { hidden = false; }
    card.hidden = !info?.chromeos || hidden;
    document.getElementById('chromeOsAndroidBtn')?.addEventListener('click', () => { void api.openLink?.(ANDROID_RELEASES); });
    document.getElementById('chromeOsHideBtn')?.addEventListener('click', () => {
      card.hidden = true;
      try { storage?.setItem('gte.chromeOsNoticeHidden', '1'); } catch { /* private window */ }
    });
    return Boolean(info?.chromeos);
  }
  function wireBugReport(api = root.garlicEnhanced) {
    const button = document.getElementById('bugReportBtn');
    const status = document.getElementById('bugReportStatus');
    if (!api?.bugReport || !button || button.dataset.wired) return false;
    button.dataset.wired = '1';
    const failed = error => uiText`Could not save the bug report: ${root.GarlicBackendText?.clean(error.message) || error.message}`;
    button.addEventListener('click', async () => {
      const details = reportDetails();
      const container = document.getElementById('log');
      const raw = !details.includeLog ? '' : root.GarlicActivityLog && container ? root.GarlicActivityLog.rawText(container) : container?.textContent || '';
      const log = root.GarlicPrivateText ? root.GarlicPrivateText.redact(raw) : raw;
      button.disabled = true;
      status.textContent = uiText('Preparing the bug report…');
      try {
        const result = await api.bugReport(log, details);
        status.textContent = result ? uiText`Bug report saved: ${result.name} (${readableSize(result.bytes)}). Attach it to an issue on the project page.` : '';
      } catch (error) {
        status.textContent = failed(error);
      } finally {
        button.disabled = false;
      }
    });
    // A few lines to paste in the issue: version, system, what happened.
    const summary = document.getElementById('bugSummaryBtn');
    if (summary && api.bugSummary) {
      summary.addEventListener('click', async () => {
        try {
          const text = await api.bugSummary(reportDetails());
          await root.navigator.clipboard.writeText(text);
          status.textContent = uiText('Summary copied. Paste it in the issue.');
        } catch (error) {
          status.textContent = uiText`Could not copy the summary: ${root.GarlicBackendText?.clean(error.message) || error.message}`;
        }
      });
    }
    return true;
  }

  // Function = Help Search
  // Filters the questions of the Help page as you type and opens the ones
  // that match; clearing the search folds them back.
  function wireHelpSearch() {
    const input = document.getElementById('helpSearch');
    const page = document.getElementById('helpPage');
    const empty = document.getElementById('helpNoResult');
    if (!input || !page || input.dataset.wired) return false;
    input.dataset.wired = '1';
    const fold = text => text.toLocaleLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');
    const opened = new Map();
    const apply = () => {
      const words = fold(input.value).split(/\s+/).filter(Boolean);
      const items = [...page.querySelectorAll('details.faq')];
      let shown = 0;
      for (const item of items) {
        if (!opened.has(item)) opened.set(item, item.open);
        const text = fold(item.textContent || '');
        const match = words.every(word => text.includes(word));
        item.hidden = !match;
        if (match) shown++;
        item.open = words.length ? match : opened.get(item);
      }
      if (!words.length) opened.clear();
      // A group title stays only when one of its questions is shown.
      for (const heading of page.querySelectorAll('.help-group')) {
        let next = heading.nextElementSibling, visible = false;
        while (next && !next.classList.contains('help-group') && next.matches('details.faq')) {
          if (!next.hidden) visible = true;
          next = next.nextElementSibling;
        }
        heading.hidden = !visible;
      }
      if (empty) empty.hidden = !words.length || shown > 0;
    };
    input.addEventListener('input', apply);
    input.addEventListener('keydown', event => {
      if (event.key === 'Escape' && input.value) { input.value = ''; apply(); event.stopPropagation(); }
    });
    return true;
  }

  // Function = Auto Discovery
  // From the second start on, look for PS5s by clicking "Find PlayStations"
  // once the window is ready. The first start leaves the guide in charge.
  // Settings → "When the app starts" turns it off (kept in localStorage).
  const AUTO_KEY = 'gte.autoDiscover';
  const STARTED_KEY = 'gte.started';
  function storageGet(key) {
    try { return root.localStorage?.getItem(key) ?? null; } catch { return null; }
  }
  function storageSet(key, value) {
    try { root.localStorage?.setItem(key, value); } catch { /* private storage unavailable */ }
  }
  function wireAutoDiscover({ delay = 1200, setTimer = setTimeout }: any = {}) {
    const toggle = document.getElementById('autoDiscoverToggle');
    const button = document.getElementById('discoverBtn');
    if (!toggle || !button || toggle.dataset.wired) return false;
    toggle.dataset.wired = '1';
    toggle.checked = storageGet(AUTO_KEY) !== '0';
    toggle.addEventListener('change', () => storageSet(AUTO_KEY, toggle.checked ? '1' : '0'));
    const firstStart = storageGet(STARTED_KEY) !== '1';
    storageSet(STARTED_KEY, '1');
    if (firstStart || !toggle.checked) return false;
    // The settings load right after the window: wait until the button is ready.
    let attempts = 10;
    const run = () => {
      if (!toggle.checked) return;
      if (button.disabled && --attempts > 0) { setTimer(run, 500); return; }
      if (!button.disabled) button.click();
    };
    setTimer(run, delay);
    return true;
  }

  // Function = What's New
  // After an update, the "In short" notes of the new version, once.
  async function wireWhatsNew(api = root.garlicEnhanced, storage = root.localStorage) {
    const dialog = document.getElementById('whatsNewDialog');
    if (!api?.whatsNew || !dialog || typeof dialog.showModal !== 'function') return false;
    const key = 'gte.seenVersion';
    let seen = null;
    try { seen = storage?.getItem(key); } catch {}
    const { version, notes } = await api.whatsNew();
    try { storage?.setItem(key, version); } catch {}
    // A first start is not an update; an unchanged version has been seen.
    if (!seen || seen === version || !notes || !root.GarlicReleaseNotes) return false;
    document.getElementById('whatsNewHeading').textContent = uiText`What's new in ${version}`;
    root.GarlicReleaseNotes.show(document.getElementById('whatsNewNotes'), notes, { text: uiText, openLink: url => api.openLink(url) });
    document.getElementById('whatsNewClose').addEventListener('click', () => dialog.close(), { once: true });
    // Not over another dialog (update prompt, pairing…).
    const open = () => {
      if (document.querySelector('dialog[open]')) { setTimeout(open, 1500); return; }
      dialog.showModal();
    };
    setTimeout(open, 1200);
    return true;
  }

  // Function = Keyboard Shortcuts
  // Ctrl/Cmd+F: the search box of the page shown (or the log's).
  // F5: refresh the page shown (Console: find PlayStations again;
  //   Library: reload the saves; History: reload the list). Never a transfer.
  // Esc: clear the log search, then close the open log.
  function wireShortcuts() {
    if (document.body?.dataset.shortcutsWired) return false;
    if (document.body) document.body.dataset.shortcutsWired = '1';
    const visible = element => Boolean(element) && !element.disabled && !element.closest('[hidden]') && element.getClientRects().length > 0;
    const currentPage = () => [...document.querySelectorAll('.page')].find(page => !page.hidden);
    const dock = () => document.getElementById('logDock');
    const logSearch = () => document.getElementById('logSearch');
    const REFRESH = { consolePage: 'discoverBtn', libraryPage: 'refreshMySavesBtn' };
    document.addEventListener('keydown', event => {
      if (event.defaultPrevented || event.isComposing) return;
      // Dialogs and the save editor keep their own keys.
      if (document.querySelector('dialog[open]')) return;
      const command = event.ctrlKey || event.metaKey;
      const key = event.key;
      if (command && !event.altKey && !event.shiftKey && key.toLowerCase() === 'f') {
        const page = currentPage();
        const box: any = [...(page?.querySelectorAll('input[type="search"]') || [])].find(visible);
        event.preventDefault();
        if (box) { box.focus(); box.select?.(); return; }
        dock()?.classList.add('expanded');
        logSearch()?.focus();
        return;
      }
      // GarlicTransfer Enhanced 0.5.0: Alt+1 to Alt+7 open the sidebar pages
      // (0.6.0: Alt+8 the Save Editor, 0.6.1: Alt+9 Guided Save, so the other numbers stay the same).
      const PAGE_KEYS = ['console', 'download', 'upload', 'library', 'history', 'settings', 'help', 'saveEditor', 'guided'];
      // The physical key, so AZERTY and other layouts work the same.
      const digit = /^Digit([1-9])$/.exec(event.code || '')?.[1] || (/^[1-9]$/.test(key) ? key : '');
      if (event.altKey && !command && !event.shiftKey && digit) {
        const button = document.querySelector(`.nav-item[data-page="${PAGE_KEYS[Number(digit) - 1]}"]`);
        if (visible(button)) {
          event.preventDefault();
          button.click();
          button.focus();
        }
        return;
      }
      if (key === 'F5' && !command && !event.altKey) {
        event.preventDefault();
        const page = currentPage();
        if (page?.id === 'historyPage') { document.querySelector('.nav-item[data-page="history"]')?.click(); return; }
        const button = document.getElementById(REFRESH[page?.id]);
        if (visible(button)) button.click();
        return;
      }
      if (key === 'Escape') {
        const search = logSearch();
        if (search && search.value && document.activeElement === search) return; // handled by the box
        if (dock()?.classList.contains('expanded') && (document.activeElement === document.body || dock().contains(document.activeElement))) {
          dock().classList.remove('expanded');
          document.activeElement?.blur?.();
        }
      }
    });
    return true;
  }

  // Function = Settings Backup
  // Export / import the settings file (enhanced/settings_backup.cjs). The
  // window keeps some choices itself (gte.* keys); they travel in the file.
  function wireSettingsBackup(api = root.garlicEnhanced, storage = root.localStorage) {
    const exportButton = document.getElementById('settingsExportBtn');
    const importButton = document.getElementById('settingsImportBtn');
    const note = document.getElementById('settingsBackupStatus');
    if (!api?.exportSettings || !exportButton || !importButton || exportButton.dataset.wired) return false;
    exportButton.dataset.wired = '1';
    const say = value => {
      const message = root.GarlicBackendText?.clean ? root.GarlicBackendText.clean(value) : value;
      if (root.GarlicPrivateText) root.GarlicPrivateText.fill(note, message); else note.textContent = message;
    };
    const preferences = () => {
      const result: any = {};
      try {
        for (let index = 0; index < (storage?.length || 0); index++) {
          const key = storage.key(index);
          if (key?.startsWith('gte.')) result[key] = storage.getItem(key);
        }
      } catch { /* private storage unavailable */ }
      return result;
    };
    exportButton.addEventListener('click', async () => {
      try {
        const result = await api.exportSettings(preferences());
        if (result) say(uiText`Settings saved to ${result.file} (${result.accounts} PSN account(s)).`);
      } catch (error) {
        say(uiText`Could not export the settings: ${error.message}`);
      }
    });
    importButton.addEventListener('click', async () => {
      try {
        const result = await api.importSettings();
        if (!result) return;
        try { for (const [key, value] of Object.entries<string>(result.preferences || {})) storage?.setItem(key, value); } catch {}
        const skipped = result.skippedPaths?.length
          ? ` ${uiText`This PC has no folder ${result.skippedPaths.join(', ')}: the saves folder was kept.`}` : '';
        say(uiText`Settings imported, with ${result.accounts} PSN account(s). The window reloads.` + skipped);
        setTimeout(() => { void api.reloadWindow?.(); }, skipped ? 4000 : 1500);
      } catch (error) {
        say(uiText`Could not import the settings: ${error.message}`);
      }
    });
    return true;
  }

  // Function = GarlicSaves Status
  // Queue and volunteer workers online, in the sidebar, while GarlicSaves
  // workers are in use. A transfer that starts while GarlicSaves is busy
  // says so in the log, so a long wait is not a surprise.
  const STATUS_EVERY_MS = 3 * 60 * 1000;
  // Function = Waiting Jobs
  // The same figure as the big "Jobs waiting" tile of the statistics panel:
  // the free queue, or the member's Priority Queue (all queues on an older
  // server that does not split them).
  function waitingJobs(status, priorityActive = false) {
    const queue = priorityActive ? status?.priorityQueued : status?.freeQueued;
    return Number.isSafeInteger(queue) ? queue : status?.queued;
  }
  function garlicStatusText(status, priorityActive = false) {
    if (!status || status.error) return { level: 'unknown', text: uiText('Status unavailable') };
    if (status.level === 'down') return { level: 'down', text: uiText('No worker online right now') };
    const waiting = waitingJobs(status, priorityActive);
    if (status.level === 'busy') return { level: 'busy', text: uiText`Busy: ${waiting} waiting, ${status.workersOnline} workers` };
    return { level: 'ok', text: uiText`${status.workersOnline} workers online, ${waiting} waiting` };
  }
  function wireGarlicStatus(api = root.garlicEnhanced, { every = STATUS_EVERY_MS, setTimer = setInterval, log = root.GarlicActivityLog }: any = {}) {
    const badge = document.getElementById('garlicStatus');
    const detail = document.getElementById('garlicStatusDetail');
    const workers = document.getElementById('useRemoteOracle');
    if (!api?.garlicStatus || !badge || !detail || badge.dataset.wired) return false;
    badge.dataset.wired = '1';
    const dialog = document.getElementById('garlicStatsDialog');
    const body = document.getElementById('garlicStatsBody');
    const refreshButton = document.getElementById('garlicStatsRefresh');
    const checked = document.getElementById('garlicStatsChecked');
    // The main process reads GarlicSaves every 5 seconds and sends each result
    // (garlic_status.cjs, createStatusWatch): it keeps going when the window
    // is minimized or behind another application. Without it (older preload,
    // tests), the page asks by itself every few minutes.
    const pushed = typeof api.onGarlicStatus === 'function' && typeof api.watchGarlicStatus === 'function';
    let last = null, lastAt = 0, checkedAt = '', warnedFor = null;
    let good = null, panelLoading = false, panelDirty = false, panelSignature = '', badgeText = '';
    let watching = null, panelTimer = null;
    // Priority Queue membership: the panel shows the free queue (XX/500) or,
    // for members, their queue. Read when the panel opens (once a minute at
    // most) and whenever the Settings card reads it (after a purchase too).
    let priority = null, priorityAt = 0, priorityReading = null;
    const membership = () => (priority?.state === 'ok' ? priority.membership || null : null);
    const readPriority = async (force = false) => {
      if (typeof api.priorityStatus !== 'function') return;
      if (!force && Date.now() - priorityAt < 60000) return;
      if (priorityReading) return priorityReading;
      priorityReading = (async () => {
        let status;
        try { status = await api.priorityStatus(); } catch { status = null; }
        if (status) announcePriority(status);
      })();
      try { await priorityReading; } finally { priorityReading = null; }
    };
    document.addEventListener('garlic-priority', event => {
      const before = membership()?.state === 'active';
      priority = event.detail; priorityAt = Date.now();
      const now = membership()?.state === 'active';
      if (last) { paint(); void announceFreeQueue(); }
      drawPanel(true);
      // Bought or ended: read the queues again for the new view.
      if (before !== now && dialog?.open) void refreshPanel();
    });
    const language = () => document.documentElement.lang || 'en';
    const signature = status => { try { return JSON.stringify(status); } catch { return String(Math.random()); } };
    // Only what changed is drawn again, so a refresh during a transfer costs
    // nothing when GarlicSaves did not change.
    // "Notify me when GarlicSaves can take jobs again": shown while no worker
    // is online or the free queue is closed (for a free user). The 5-second
    // status already read is enough: no extra request.
    const notifyRow = document.getElementById('garlicNotifyRow');
    const notifyBox = document.getElementById('garlicNotifyBack');
    const blocked = status => Boolean(status && !status.error
      && (status.level === 'down' || (membership()?.state !== 'active' && status.freeQueueClosed === true)));
    const checkNotify = () => {
      const stuck = blocked(last);
      if (notifyRow) notifyRow.hidden = !stuck && !notifyBox?.checked;
      if (!notifyBox?.checked || stuck || !last || last.error) return;
      notifyBox.checked = false;
      if (notifyRow) notifyRow.hidden = true;
      try {
        if (typeof root.Notification === 'function') new root.Notification(uiText('GarlicSaves is back'), { body: uiText('GarlicSaves can take jobs again.') });
      } catch { /* notifications off */ }
      if (log?.appendStep && document.getElementById('log')) {
        log.appendStep(document.getElementById('log'), { raw: '[enhanced] GarlicSaves available again', text: uiText('GarlicSaves can take jobs again.'), level: 'success' });
      }
    };
    const paint = () => {
      checkNotify();
      const { level, text } = garlicStatusText(last, membership()?.state === 'active');
      const next = `${level}|${text}`;
      if (next === badgeText) return;
      badgeText = next;
      badge.dataset.level = level;
      detail.textContent = text;
      detail.title = text;
      badge.classList.toggle('connected', level === 'ok');
    };
    const paintChecked = () => {
      if (!checked) return;
      const date = new Date(checkedAt || lastAt || 0);
      checked.textContent = Number.isFinite(date.getTime()) && date.getTime() > 0
        ? uiText`Checked at ${date.toLocaleTimeString(language(), { hour: '2-digit', minute: '2-digit', second: '2-digit' })}` : '';
    };
    const drawPanel = (force = false) => {
      if (!body || !root.GarlicStatsView || !dialog?.open) return;
      if (document.hidden) { panelDirty = true; return; }
      if (last && !last.error) good = last;
      const next = `${panelLoading}|${membership()?.state || ''}|${signature(last)}`;
      if (force || panelDirty || next !== panelSignature) {
        panelSignature = next; panelDirty = false;
        root.GarlicStatsView.render(body, last, { t: uiText, language: language(), previous: good, loading: panelLoading, priority: membership() });
      }
      paintChecked();
    };
    // GarlicTransfer Enhanced: tell the free-queue cards (free_queue_view.js)
    // whether the free queue is closed or open, live. The cards for this
    // account (closed without a Priority Queue) only follow once the
    // Priority Queue status is known. A change between closed and open is
    // also written in the log.
    let freeQueueSent = '', freeQueueLogged = '';
    const announceFreeQueue = async () => {
      const view = root.GarlicFreeQueueView;
      if (!view) return;
      if (view.suspended(last, false) && !priorityAt) await readPriority(true);
      const state = view.state(last);
      const suspended = view.suspended(last, membership()?.state === 'active');
      const queued = Number.isSafeInteger(last?.freeQueued) ? last.freeQueued : null;
      const reopenIn = Number.isSafeInteger(last?.freeQueueReopenIn) ? last.freeQueueReopenIn : 0;
      const key = `${state}|${suspended}|${queued}|${reopenIn}|${checkedAt}`;
      if (key === freeQueueSent) return;
      freeQueueSent = key;
      document.dispatchEvent(new root.CustomEvent('garlic-free-queue', { detail: { state, suspended, queued, reopenIn, at: checkedAt } }));
      if ((state === 'closed' || state === 'open') && state !== freeQueueLogged) {
        const before = freeQueueLogged;
        freeQueueLogged = state;
        // The first reading is only written when the queue is closed.
        if ((before || state === 'closed') && log?.appendStep && document.getElementById('log')) {
          log.appendStep(document.getElementById('log'), state === 'closed'
            ? { raw: '[enhanced] GarlicSaves free queue closed', text: uiText('The GarlicSaves free queue is closed.'), level: 'warning' }
            : { raw: '[enhanced] GarlicSaves free queue open', text: uiText('The GarlicSaves free queue is open again.'), level: 'success' });
        }
      }
    };
    const apply = (status, at = '') => {
      last = status; lastAt = Date.now(); checkedAt = at || new Date(lastAt).toISOString();
      paint(); drawPanel();
      void announceFreeQueue();
    };
    const syncWatch = () => {
      badge.hidden = workers ? !workers.checked : false;
      const next = !badge.hidden || Boolean(dialog?.open);
      if (!pushed || next === watching) return;
      watching = next;
      void Promise.resolve(api.watchGarlicStatus(next)).catch(() => {});
    };
    const refresh = async (force = false) => {
      syncWatch();
      if (!force && (badge.hidden || document.hidden)) return last;
      // A recent pushed value is enough for the log warning.
      if (!force && pushed && last && Date.now() - lastAt < 10000) return last;
      let status;
      try { status = await api.garlicStatus(force); } catch (error) { status = { error: error.message }; }
      apply(status);
      return last;
    };
    if (pushed) api.onGarlicStatus(update => { if (update && typeof update === 'object') apply(update.status || { error: 'Status unavailable' }, update.checkedAt); });
    // "Refresh": asks GarlicSaves again now; the button says it is working and
    // cannot be pressed twice.
    const refreshPanel = async () => {
      if (panelLoading) return;
      panelLoading = true;
      refreshButton?.setAttribute('aria-busy', 'true');
      if (refreshButton) refreshButton.disabled = true;
      drawPanel();
      try { await refresh(true); } finally {
        panelLoading = false;
        refreshButton?.removeAttribute('aria-busy');
        if (refreshButton) refreshButton.disabled = false;
        drawPanel(true);
      }
    };
    const openPanel = () => {
      if (!dialog || typeof dialog.showModal !== 'function' || !body) { void refresh(true); return; }
      if (!dialog.open) dialog.showModal();
      syncWatch();
      drawPanel(true);
      void refreshPanel();
      void readPriority();
      if (!pushed) {
        clearInterval(panelTimer);
        panelTimer = setInterval(() => { if (dialog.open && !document.hidden) void refreshPanel(); }, 30000);
      }
    };
    dialog?.addEventListener('close', () => { clearInterval(panelTimer); panelTimer = null; syncWatch(); });
    document.addEventListener('visibilitychange', () => { if (!document.hidden && panelDirty) drawPanel(true); });
    document.getElementById('garlicStatsClose')?.addEventListener('click', () => dialog.close());
    refreshButton?.addEventListener('click', () => { void refreshPanel(); });
    document.getElementById('garlicStatsSite')?.addEventListener('click', () => { void api.openLink?.('https://garlicsaves.com/stats'); });
    badge.addEventListener('click', openPanel);
    workers?.addEventListener('change', () => { void refresh(); });
    if (!pushed) setTimer(() => { void refresh(); }, every);
    log?.subscribe?.((container, row) => {
      if (row.dataset.level !== 'section' || container.id !== 'log' || !workers?.checked) return;
      if (warnedFor === row) return;
      warnedFor = row;
      void refresh().then(status => {
        if (!status || status.error || status.level === 'ok') return;
        const raw = status.level === 'down' ? 'GarlicSaves has no worker online right now.'
          : `GarlicSaves is busy: ${waitingJobs(status, membership()?.state === 'active')} job(s) waiting for ${status.workersOnline} worker(s).`;
        const text = status.level === 'down'
          ? uiText('GarlicSaves has no worker online right now. Steps that need keys wait until a worker comes back.')
          : uiText`GarlicSaves is busy: ${waitingJobs(status, membership()?.state === 'active')} job(s) waiting for ${status.workersOnline} worker(s). Steps that need keys may take longer than usual.`;
        log.appendStep(container, { raw, text, level: 'warning' });
      });
    });
    setTimeout(() => { if (pushed) syncWatch(); void refresh(); }, 1500);
    return true;
  }

  // Upload watchdog (enhanced/upload_watch.cjs): after how many minutes of
  // silence from the PS5 an upload stops; 0 = never (the PS5 may wait for the
  // player to confirm the copy). Kept per computer in localStorage.
  const UPLOAD_STOP_CHOICES = [3, 6, 10, 0];
  function uploadStopMinutes(storage = root.localStorage) {
    let stored = null;
    try { stored = storage?.getItem('gte.uploadStopMinutes'); } catch { stored = null; }
    const minutes = Number(stored);
    return stored !== null && UPLOAD_STOP_CHOICES.includes(minutes) ? minutes : 6;
  }
  function wireUploadStop(storage = root.localStorage) {
    const select = document.getElementById('uploadStopAfter');
    if (!select || select.dataset.wired) return false;
    select.dataset.wired = '1';
    select.value = String(uploadStopMinutes(storage));
    select.addEventListener('change', () => {
      try { storage?.setItem('gte.uploadStopMinutes', select.value); } catch { /* private window: keep the default */ }
    });
    return true;
  }

  // GarlicTransfer Enhanced 0.5.0: how long to wait for GarlicSaves (busy or
  // closed free queue) before giving up, in minutes; also the pairing window.
  const ORACLE_WAIT_CHOICES = [10, 30, 60];
  function oracleWaitMinutes(storage = root.localStorage) {
    let stored = null;
    try { stored = storage?.getItem('gte.oracleWaitMinutes'); } catch { stored = null; }
    const minutes = Number(stored);
    return ORACLE_WAIT_CHOICES.includes(minutes) ? minutes : 30;
  }
  function wireOracleWait(storage = root.localStorage) {
    const select = document.getElementById('oracleWaitMinutes');
    if (!select || select.dataset.wired) return false;
    select.dataset.wired = '1';
    select.value = String(oracleWaitMinutes(storage));
    select.addEventListener('change', () => {
      try { storage?.setItem('gte.oracleWaitMinutes', select.value); } catch { /* private window: keep the default */ }
    });
    return true;
  }

  // GarlicTransfer Enhanced 0.5.5: how long pairing waits (the PS5 approval and
  // the GarlicSaves keys, which wait in the queue too), 5 to 30 minutes.
  const PAIR_WAIT_CHOICES = [5, 10, 15, 20, 25, 30];
  function pairWaitMinutes(storage = safeStorage()) {
    let stored = null;
    try { stored = storage?.getItem('gte.pairWaitMinutes'); } catch { stored = null; }
    const minutes = Number(stored);
    return PAIR_WAIT_CHOICES.includes(minutes) ? minutes : 5;
  }
  function wirePairWait(storage = safeStorage()) {
    const select = document.getElementById('pairWaitMinutes');
    if (!select || select.dataset.wired) return false;
    select.dataset.wired = '1';
    select.value = String(pairWaitMinutes(storage));
    select.addEventListener('change', () => {
      try { storage?.setItem('gte.pairWaitMinutes', select.value); } catch { /* private window: keep the default */ }
    });
    return true;
  }

  // Interface size (90 to 125 %), applied at once by the main process and kept
  // with the window size (enhanced/window_state.cjs).
  async function wireZoom(api = root.garlicEnhanced) {
    const select = document.getElementById('interfaceZoom');
    if (!select || !api?.zoom || select.dataset.wired) return false;
    select.dataset.wired = '1';
    try { select.value = String(await api.zoom()); } catch { select.value = '1'; }
    select.addEventListener('change', async () => {
      try { select.value = String(await api.zoom(Number(select.value))); } catch { /* keep the choice shown */ }
    });
    return true;
  }

  // Session logs on disk (enhanced/session_log.cjs): open their folder, and
  // after a launch that did not close normally, say so in the log and in Help
  // → Report a problem (the report then carries that launch's log).
  async function wireSessionLogs(api = root.garlicEnhanced, log = root.GarlicActivityLog) {
    const button = document.getElementById('openLogsBtn');
    if (button && api?.openLogsFolder && !button.dataset.wired) {
      button.dataset.wired = '1';
      button.addEventListener('click', () => { void api.openLogsFolder(); });
    }
    if (!api?.previousSession) return null;
    let previous = null;
    try { previous = await api.previousSession(); } catch { previous = null; }
    if (!previous?.crashed) return previous;
    const notice = document.getElementById('crashNotice');
    if (notice) notice.hidden = false;
    const container = document.getElementById('log');
    const text = uiText('GarlicTransfer Enhanced did not close normally last time. Help → Report a problem adds that log to the report.');
    if (log?.appendStep && container) log.appendStep(container, { raw: `[enhanced] previous session ${previous.name} did not close`, text, level: 'warning' });
    return previous;
  }

  // Help → "The PS5 is not found?" (enhanced/network_check.cjs).
  function wireNetworkCheck(api = root.garlicEnhanced, clipboard = root.navigator?.clipboard) {
    const button = document.getElementById('networkCheckBtn');
    const list = document.getElementById('networkCheckResults');
    if (!api?.networkCheck || !button || !list || button.dataset.wired) return false;
    button.dataset.wired = '1';
    const input = document.getElementById('networkCheckPs5');
    const repair = document.getElementById('networkRepairBtn');
    const copy = document.getElementById('networkCopyBtn');
    const status = document.getElementById('networkCheckStatus');
    const marks = { ok: '✓', warn: '!', fail: '✕', info: 'i' };
    let lastText = '';
    // The chosen PS5's address fills the field when it is empty.
    const fillAddress = () => {
      const option = document.getElementById('consoleSelect')?.selectedOptions?.[0];
      const host = option?.dataset?.host || option?.value || '';
      if (input && !input.value && /^\d{1,3}(\.\d{1,3}){3}$/.test(host)) input.value = host;
    };
    const show = report => {
      list.replaceChildren();
      const lines = [];
      for (const item of report.results || []) {
        const row = document.createElement('li');
        row.className = `network-check-item is-${item.state}`;
        const mark = document.createElement('span');
        mark.className = 'network-check-mark';
        mark.textContent = marks[item.state] || '·';
        mark.setAttribute('aria-hidden', 'true');
        const text = document.createElement('div');
        const title = document.createElement('strong');
        // 0.5.0: templates come with their parts, so the values stay out of the key.
        const shown = (text, raw) => (raw?.parts ? uiText(raw.parts, ...raw.values) : uiText(text));
        title.textContent = shown(item.title, item.titleText);
        text.append(title);
        if (item.detail) {
          const detail = document.createElement('p');
          detail.textContent = shown(item.detail, item.detailText);
          text.append(detail);
        }
        row.append(mark, text);
        list.append(row);
        lines.push(`[${item.state}] ${item.title}${item.detail ? ` — ${item.detail}` : ''}`);
      }
      lastText = lines.join('\n');
      renderSteps(report);
      if (repair) repair.hidden = !(report.platform === 'win32' && (report.results || []).some(item => item.fix === 'repair'));
      if (copy) copy.hidden = !lines.length;
    };
    // 0.5.5 (A3): the five steps, green / orange / red, each with its action.
    const stepList = document.getElementById('networkCheckSteps');
    const details = document.getElementById('networkCheckDetails');
    const STEP_TITLES = {
      network: () => uiText('Same network as the PS5'), firewall: () => uiText('Firewall'), ports: () => uiText('Ports free'),
      ipv6: () => uiText('IPv6 link-local'), vpn: () => uiText('VPN and virtual cards'),
    };
    const STATE_TEXT = { ok: () => uiText('OK'), warn: () => uiText('To check'), fail: () => uiText('Problem'), skip: () => uiText('Not checked') };
    const ACTIONS = {
      repair: () => uiText('Open the firewall for the app'),
      'vpn-settings': () => uiText('Turn off the VPN for this network'),
      'firewall-settings': () => uiText('Open the firewall settings'),
    };
    const renderSteps = report => {
      if (!stepList) return;
      const steps = Array.isArray(report.steps) ? report.steps : [];
      stepList.replaceChildren();
      stepList.hidden = !steps.length;
      if (details) details.hidden = !(report.results || []).length;
      steps.forEach((step, index) => {
        const row = document.createElement('li');
        row.className = `network-step is-${step.state}`;
        const number = document.createElement('span');
        number.className = 'network-step-number';
        number.textContent = String(index + 1);
        const body = document.createElement('div');
        body.className = 'network-step-body';
        const head = document.createElement('div');
        head.className = 'network-step-head';
        const title = document.createElement('strong');
        title.textContent = STEP_TITLES[step.id]?.() || step.title;
        const badge = document.createElement('span');
        badge.className = 'network-step-state';
        badge.textContent = (STATE_TEXT[step.state] || STATE_TEXT.skip)();
        head.append(title, badge);
        body.append(head);
        const worst = (step.items || []).find(item => item.state === step.state) || (step.items || [])[0];
        if (worst) {
          const text = document.createElement('p');
          const shown = (value, raw) => (raw?.parts ? uiText(raw.parts, ...raw.values) : uiText(value));
          text.textContent = shown(worst.title, worst.titleText);
          body.append(text);
        }
        if (step.action && ACTIONS[step.action] && !(step.action === 'repair' && report.platform !== 'win32')) {
          const action = document.createElement('button');
          action.type = 'button';
          action.className = 'network-step-action';
          action.textContent = ACTIONS[step.action]();
          action.addEventListener('click', () => {
            if (step.action === 'repair') repair?.click();
            else void api.openNetworkSettings?.(step.action);
          });
          body.append(action);
        }
        row.append(number, body);
        stepList.append(row);
      });
    };
    const run = async () => {
      fillAddress();
      button.disabled = true;
      status.textContent = uiText('Checking the network…');
      try {
        show(await api.networkCheck(input?.value.trim() || ''));
        status.textContent = '';
      } catch (error) {
        status.textContent = uiText`The check failed: ${error.message}`;
      } finally {
        button.disabled = false;
      }
    };
    button.addEventListener('click', () => { void run(); });
    repair?.addEventListener('click', async () => {
      repair.disabled = true;
      status.textContent = uiText('Windows asks for administrator approval…');
      try {
        await api.networkRepair();
        status.textContent = uiText('Network repaired. Checking again…');
        await run();
        status.textContent = uiText('Network repaired. Click “Find PlayStations” on the Console page.');
      } catch (error) {
        status.textContent = uiText`The repair did not finish: ${root.GarlicBackendText?.clean(error.message) || error.message}`;
      } finally {
        repair.disabled = false;
      }
    });
    copy?.addEventListener('click', async () => {
      try {
        await clipboard.writeText(root.GarlicPrivateText ? root.GarlicPrivateText.redact(lastText) : lastText);
        status.textContent = uiText('Copied. Paste it on Discord or in an issue.');
      } catch {
        status.textContent = uiText('Could not copy. Select the text and copy it by hand.');
      }
    });
    return true;
  }

  // Help → "A code on the PS5 screen?" (enhanced/ps5_errors.js). Codes met in
  // transfers are explained; any other gets the general advice and the PS5's
  // own wording stays the reference.
  function wirePs5Code(errors = root.GarlicPs5Errors) {
    const button = document.getElementById('ps5CodeBtn');
    const input = document.getElementById('ps5CodeInput');
    const status = document.getElementById('ps5CodeStatus');
    if (!errors || !button || !input || button.dataset.wired) return false;
    button.dataset.wired = '1';
    const explain = () => {
      const typed = input.value.trim().toUpperCase().replace(/\s+/g, '');
      const code = /^([A-Z]{2}-\d{5,6})(?:-\d)?$/.exec(typed);
      if (!code) {
        status.textContent = uiText('Type the code as the PS5 shows it, for example NW-102264-3.');
        return;
      }
      status.textContent = '';
      const known = code[1] === 'NW-102264' ? { ...errors.closedAfterPower(), code: typed } : errors.screenCode(typed);
      void errors.show(known);
    };
    button.addEventListener('click', explain);
    input.addEventListener('keydown', event => { if (event.key === 'Enter') explain(); });
    return true;
  }

  // Function = Page Links
  // 0.5.1: a button with data-go-page="download" opens that page (empty states).
  function wirePageLinks() {
    if (!document.body || document.body.dataset.pageLinks) return false;
    document.body.dataset.pageLinks = '1';
    document.addEventListener('click', event => {
      const page = event.target?.closest?.('[data-go-page]')?.dataset.goPage;
      if (page) document.querySelector(`.nav-item[data-page="${page}"]`)?.click();
    });
    return true;
  }

  function start() {
    wirePageLinks();
    wireShortcuts();
    wireGarlicStatus();
    wireSettingsBackup();
    wireActivityLog();
    wireMenuPlacement();
    renderSupport().catch(() => {});
    wireForgetPairings();
    wirePriority();
    wireTempFiles();
    wireUploadStop();
    wireOracleWait();
    wirePairWait();
    wireTesterMode();
    void wireChromeOsNotice();
    root.GarlicGlobalSearch?.wire();
    root.GarlicAutoBackup?.wire();
    // Read when Settings opens: the start does not wait for one more answer.
    document.querySelector('[data-page="settings"]')?.addEventListener('click', () => { void root.GarlicAutoBackup?.wireKeep?.(); });
    wireZoom().catch(() => {});
    wireHistory();
    wireSaveEditor();
    wireBugReport();
    wireSessionLogs().catch(() => {});
    wireNetworkCheck();
    wirePs5Code();
    wireHelpSearch();
    if (root.garlicApp) wireAutoDiscover();
    wireWhatsNew().catch(() => {});
    wireLegacyLibrary().catch(() => {});
  }

  root.GarlicEnhancedUi = { wirePageLinks, wireShortcuts, wireSettingsBackup, wireGarlicStatus, garlicStatusText, renderSupport, wireForgetPairings, wirePriority, wireTempFiles, wireHistory, wireSaveEditor, wireBugReport, wireHelpSearch, reportDetails, historyItem, historyQueueItem, filterHistory, historyStats, wireAutoDiscover, wireWhatsNew, wireLegacyLibrary, wireActivityLog, wireMenuPlacement, placeMenu, readableSize, uploadStopMinutes, wireUploadStop, oracleWaitMinutes, wireOracleWait, pairWaitMinutes, wirePairWait, testerMode, wireTesterMode, wireChromeOsNotice, wireZoom, wireSessionLogs, wireNetworkCheck, wirePs5Code };
  if (typeof module !== 'undefined' && module.exports) module.exports = root.GarlicEnhancedUi;
  if (document?.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', start, { once: true });
  } else if (document) {
    start();
  }
})(typeof window !== 'undefined' ? window : globalThis);
