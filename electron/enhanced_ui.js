// Settings additions of GarlicTransfer Enhanced: support links and the
// "based on GarlicTransfer" line. Kept out of renderer.js so upstream
// updates merge cleanly.
(function (root) {
  const document = root.document;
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
    about.textContent = uiText`${info.displayName} ${info.version}, based on GarlicTransfer ${info.upstreamVersion} by earthonion (${info.upstreamRepository}).`;
    return true;
  }

  // Function = Forget Saved Pairings
  function wireForgetPairings(api = root.garlicEnhanced, confirm = message => root.saveTransfer?.confirm(message)) {
    const button = document.getElementById('forgetPairingsBtn');
    const status = document.getElementById('forgetPairingsStatus');
    if (!api || !button || button.dataset.wired) return false;
    button.dataset.wired = '1';
    button.addEventListener('click', async () => {
      if (!await confirm(uiText('Forget every saved PS5 pairing? You will pair your PS5 again before the next transfer.'))) return;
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

  // Function = Readable Size
  function readableSize(bytes) {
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
  async function wireLegacyLibrary(api = root.garlicEnhanced, confirm = message => root.saveTransfer?.confirm(message)) {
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
    let saved = false;
    try { saved = root.localStorage?.getItem('gte.log.details') === '1'; } catch {}
    details.checked = saved;
    document.body.classList.toggle('log-show-details', saved);
    details.addEventListener('change', () => {
      document.body.classList.toggle('log-show-details', details.checked);
      try { root.localStorage?.setItem('gte.log.details', details.checked ? '1' : '0'); } catch {}
    });
    clear?.addEventListener('click', () => {
      main.replaceChildren();
      if (latest) {
        latest.textContent = '';
        delete latest.dataset.level;
      }
    });
    log.subscribe((container, row) => {
      if (container !== main || row.dataset.technical) return;
      if (latest) {
        latest.textContent = row.querySelector('.log-text')?.textContent || '';
        latest.dataset.level = row.dataset.level;
      }
      if (row.dataset.level === 'error') dock.classList.add('expanded');
    });
    return true;
  }

  function start() {
    wireActivityLog();
    renderSupport().catch(() => {});
    wireForgetPairings();
    wireLegacyLibrary().catch(() => {});
  }

  root.GarlicEnhancedUi = { renderSupport, wireForgetPairings, wireLegacyLibrary, wireActivityLog, readableSize };
  if (typeof module !== 'undefined' && module.exports) module.exports = root.GarlicEnhancedUi;
  if (document?.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', start, { once: true });
  } else if (document) {
    start();
  }
})(typeof window !== 'undefined' ? window : globalThis);
