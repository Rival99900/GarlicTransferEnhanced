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

  function start() {
    renderSupport().catch(() => {});
    wireForgetPairings();
  }

  root.GarlicEnhancedUi = { renderSupport, wireForgetPairings };
  if (typeof module !== 'undefined' && module.exports) module.exports = root.GarlicEnhancedUi;
  if (document?.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', start, { once: true });
  } else if (document) {
    start();
  }
})(typeof window !== 'undefined' ? window : globalThis);
