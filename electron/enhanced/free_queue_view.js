// GarlicTransfer Enhanced 0.5.1: the GarlicSaves free queue suspended (12/12/2026).
//
// - The card "The GarlicSaves free queue is suspended" on Download, Upload and
//   Help, shown while the statistics say so (closed and empty free queue),
//   GarlicSaves is the oracle and this account has no Priority Queue. Its
//   buttons open the Priority Queue card, the jailbroken PS5 assistant or the
//   Help answer.
// - The assistant "Set up a jailbroken PS5" (Settings → Oracle): it tests the
//   PS5 (enhanced/local_oracle_check.cjs) and, once the keys answer, switches
//   the app to that local oracle.
(function (root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.GarlicFreeQueueView = api;
})(typeof window !== 'undefined' ? window : null, function (root) {
  const uiText = root?.GarlicI18n?.t || ((source, ...values) => (typeof source === 'string' ? source
    : source.reduce((text, part, index) => text + part + (index < values.length ? values[index] : ''), '')));

  // Function = Suspended
  // The same rule as the main process (enhanced/free_queue.cjs).
  function suspended(status, priorityActive = false) {
    return Boolean(status && !status.error && !priorityActive && status.freeQueueClosed === true && status.freeQueued === 0);
  }

  // Function = Show Cards
  function showCards(document, show) {
    for (const card of document.querySelectorAll('[data-free-queue]')) card.hidden = !show;
  }

  // Function = Open Page
  function openPage(document, page) {
    document.querySelector(`.nav-item[data-page="${page}"]`)?.click();
  }

  // Function = Step Labels
  function stepTitle(id) {
    return {
      helper: uiText('Helper sent to the PS5 and running'),
      keys: uiText('Transfer keys (port 9022)'),
      saves: uiText('Encrypt, Decrypt and Resign (port 9023)'),
    }[id] || id;
  }

  // Function = Render Steps
  function renderSteps(document, list, result) {
    const marks = { ok: '✓', fail: '✕', skip: '·' };
    list.replaceChildren();
    for (const step of result?.steps || []) {
      const row = document.createElement('li');
      row.className = `network-check-item is-${step.state === 'skip' ? 'info' : step.state}`;
      const mark = document.createElement('span');
      mark.className = 'network-check-mark';
      mark.textContent = marks[step.state] || '·';
      mark.setAttribute('aria-hidden', 'true');
      const text = document.createElement('div');
      const title = document.createElement('strong');
      title.textContent = stepTitle(step.id);
      text.append(title);
      const detail = step.state === 'skip' ? uiText('Not tested: the helper is not running.')
        : step.state === 'fail' ? step.detail : '';
      if (detail) {
        const line = document.createElement('p');
        line.textContent = detail;
        text.append(line);
      }
      row.append(mark, text);
      list.append(row);
    }
  }

  // Function = Wire Assistant
  function wireAssistant(document, api = root?.garlicEnhanced) {
    const dialog = document.getElementById('localOracleDialog');
    const open = document.getElementById('localOracleSetupBtn');
    if (!dialog || dialog.dataset.wired) return null;
    dialog.dataset.wired = '1';
    const input = document.getElementById('localOracleHost');
    const test = document.getElementById('localOracleTestBtn');
    const use = document.getElementById('localOracleUseBtn');
    const remote = document.getElementById('localOracleRemoteBtn');
    const list = document.getElementById('localOracleResults');
    const status = document.getElementById('localOracleStatus');
    const oracleHost = document.getElementById('oracleHost');
    const remoteBox = document.getElementById('useRemoteOracle');
    let tested = '';

    const show = () => {
      if (!input.value && oracleHost?.value && oracleHost.value !== '192.168.0.125') input.value = oracleHost.value;
      list.replaceChildren();
      status.textContent = '';
      use.disabled = true;
      tested = '';
      if (typeof dialog.showModal === 'function' && !dialog.open) dialog.showModal();
      else dialog.setAttribute('open', '');
      input.focus();
    };
    const close = () => (typeof dialog.close === 'function' ? dialog.close() : dialog.removeAttribute('open'));
    // The Oracle choice saves like a click on its box, then Save settings.
    const apply = remoteOn => {
      if (!remoteOn && oracleHost) {
        oracleHost.value = tested;
        oracleHost.dispatchEvent(new document.defaultView.Event('input', { bubbles: true }));
        oracleHost.dispatchEvent(new document.defaultView.Event('change', { bubbles: true }));
      }
      if (remoteBox && remoteBox.checked !== remoteOn) {
        remoteBox.checked = remoteOn;
        remoteBox.dispatchEvent(new document.defaultView.Event('change', { bubbles: true }));
      }
      document.getElementById('settingsSave')?.click();
    };

    open?.addEventListener('click', show);
    document.getElementById('localOracleClose')?.addEventListener('click', close);
    input.addEventListener('input', () => { use.disabled = true; tested = ''; });
    input.addEventListener('keydown', event => { if (event.key === 'Enter') test.click(); });
    test.addEventListener('click', async () => {
      if (typeof api?.localOracleTest !== 'function') return;
      const host = input.value.trim();
      test.disabled = true;
      use.disabled = true;
      test.setAttribute('aria-busy', 'true');
      status.textContent = uiText('Sending the helper and testing the PS5… this can take 30 seconds.');
      try {
        const result = await api.localOracleTest(host);
        renderSteps(document, list, result);
        tested = result.ok ? result.host : '';
        use.disabled = !result.ok;
        status.textContent = result.ok ? uiText('This PS5 makes transfer keys. Click “Use this PS5 for keys”.')
          : uiText('The PS5 did not answer. Check that its ELF payload listener runs (port 9021) and that it is on this network.');
      } catch (error) {
        list.replaceChildren();
        status.textContent = uiText`Could not test the PS5: ${uiText(error.message)}`;
      } finally {
        test.disabled = false;
        test.removeAttribute('aria-busy');
      }
    });
    use.addEventListener('click', () => {
      if (!tested) return;
      apply(false);
      close();
    });
    remote.addEventListener('click', () => {
      apply(true);
      close();
    });
    return { show, close };
  }

  // Function = Wire
  function wire(document = root?.document, api = root?.garlicEnhanced) {
    if (!document || document.body?.dataset.freeQueueWired) return false;
    document.body.dataset.freeQueueWired = '1';
    const assistant = wireAssistant(document, api);
    let last = false;
    const remoteBox = document.getElementById('useRemoteOracle');
    const update = () => showCards(document, last && (remoteBox ? remoteBox.checked : true));
    document.addEventListener('garlic-free-queue', event => {
      last = event.detail?.suspended === true;
      update();
    });
    remoteBox?.addEventListener('change', update);
    document.addEventListener('click', event => {
      const action = event.target?.closest?.('[data-free-queue-action]')?.dataset.freeQueueAction;
      if (!action) return;
      if (action === 'priority') {
        openPage(document, 'settings');
        document.getElementById('priorityCard')?.scrollIntoView?.({ block: 'start' });
      } else if (action === 'local') {
        openPage(document, 'settings');
        assistant?.show();
      } else if (action === 'help') {
        openPage(document, 'help');
        const answer = document.getElementById('faqFreeQueue');
        if (answer) { answer.open = true; answer.scrollIntoView?.({ block: 'start' }); }
      }
    });
    return true;
  }

  if (root?.document) {
    if (root.document.readyState === 'loading') root.document.addEventListener('DOMContentLoaded', () => wire(), { once: true });
    else wire();
  }
  return { suspended, wire, wireAssistant, renderSteps, showCards };
});
