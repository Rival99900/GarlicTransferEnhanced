// The "Cloud backups" card of the Library: the backups that GarlicSaves keeps for
// Priority Queue members, the space they take, and what can be done with each.
// GarlicTransfer (0.4.32) has the upload and the restore in the right-click menu
// of a game; this card shows every backup, also of games no longer on this PC,
// and says why when the cloud cannot be used.
(function (root, build) {
  const api = build();
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.GarlicCloudView = api;
})(typeof window !== 'undefined' ? window : null, function () {
  const LIMIT = 25e9;

  // Function = Element
  function el(document, tag, className, text?) {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined) node.textContent = text;
    return node;
  }

  // Function = Backups
  // The finished ones, by game, newest first. An upload that was cut has no "ready".
  function backups(cloud) {
    const items = (Array.isArray(cloud?.backups) ? cloud.backups : []).filter(item => item?.state === 'ready' && item.id);
    const games = new Map();
    for (const item of [...items].sort((a, b) => String(b.created_at).localeCompare(String(a.created_at)))) {
      const title = item.title_id || '';
      games.set(title, [...(games.get(title) || []), item]);
    }
    return [...games].map(([title, list]) => ({ title, list }));
  }

  // Function = Used Space
  const used = cloud => (Array.isArray(cloud?.backups) ? cloud.backups : []).reduce((sum, item) => sum + (Number(item?.size_bytes) || 0), 0);

  // Function = Gigabytes
  function gigabytes(bytes, language?) {
    const digits = bytes < 1e10 ? 2 : 1;
    try { return new Intl.NumberFormat(language || undefined, { minimumFractionDigits: digits, maximumFractionDigits: digits }).format(bytes / 1e9); }
    catch { return (bytes / 1e9).toFixed(digits); }
  }

  // Function = Date Text
  function dateText(value, language) {
    const date = new Date(value);
    if (!Number.isFinite(date.getTime())) return '';
    try { return new Intl.DateTimeFormat(language || undefined, { dateStyle: 'medium', timeStyle: 'short' }).format(date); }
    catch { return date.toISOString().slice(0, 16).replace('T', ' '); }
  }

  // Function = Game Name
  // "Astro Bot - PPSA21567", the way GarlicSaves shows its games.
  const gameName = (name, title) => name && name !== title ? `${name} - ${title}` : title;

  // Function = Reason
  // Why the backups are not there, and what to do: [text, button, action].
  function reason(cloud, t) {
    if (!cloud) return [t('Checking your cloud space…')];
    switch (cloud.state) {
      case 'signedOut': return [t('Sign in to GarlicSaves to keep your saves online. Members of the Priority Queue get 25 GB.'), t('Sign in to GarlicSaves'), 'signIn'];
      case 'refused': return [t('GarlicSaves refused the key of this installation. Authorize it again.'), t('Authorize again'), 'signIn'];
      case 'otherServer': return [t('Cloud backups only work with garlicsaves.com. Another server is set in Settings → Oracle.')];
      case 'missing': return [t('GarlicSaves has no cloud space for this account yet. If you just became a member, wait a moment and press Refresh.'), t('See the plans'), 'plans'];
      case 'failed': return [t('GarlicSaves did not answer. Check your connection, then press Refresh.')];
      default: return cloud.write === true ? null
        : [t('Members of the GarlicSaves Priority Queue get 25 GB to keep their encrypted saves online, even without PlayStation Plus.'), t('See the plans'), 'plans'];
    }
  }

  // Function = Render
  // cloud: the answer of the app (cloud.rs, state), or null before the first one.
  // games: the games of this PC that can be backed up, { id, label }.
  function render(card, cloud, { t, size, name, language, busy, games = [], onUpload, onRestore, onDownload, onDelete, onPlans, onSignIn }) {
    const document = card.ownerDocument;
    const body = card.querySelector('.cloud-body');
    const picked = body.querySelector('select')?.value;
    body.replaceChildren();
    card.dataset.cloud = cloud?.state || 'loading';
    const action = (label, run, className = '') => {
      const button = el(document, 'button', className, label);
      button.type = 'button';
      button.disabled = busy;
      button.addEventListener('click', run);
      return button;
    };
    const why = reason(cloud, t);
    if (why) {
      const [text, label, step] = why;
      const line = el(document, 'div', 'cloud-offer');
      const words = el(document, 'p', 'card-hint', text);
      // The words of GarlicSaves itself: they name the exact problem.
      if (cloud?.error) words.append(' ', el(document, 'span', 'cloud-error', cloud.error));
      line.append(words);
      if (label) line.append(action(label, step === 'plans' ? onPlans : onSignIn));
      body.append(line);
      return;
    }
    const total = used(cloud), share = Math.min(1, total / LIMIT);
    const space = el(document, 'div', 'cloud-space');
    space.dataset.level = share >= 1 ? 'full' : share >= 0.9 ? 'low' : 'ok';
    const bar = el(document, 'div', 'cloud-bar');
    const fill = el(document, 'span', '');
    fill.style.width = `${Math.max(total ? 1 : 0, Math.round(share * 100))}%`;
    bar.append(fill);
    space.append(el(document, 'span', '', t`${gigabytes(total, language)} of 25 GB used`), bar);
    body.append(space);
    if (games.length) {
      const line = el(document, 'div', 'cloud-send');
      const label = el(document, 'label', '', t('Game to back up'));
      const list = el(document, 'select', '');
      const option = (value, text) => { const item = el(document, 'option', '', text); item.value = value; return item; };
      if (games.length > 1) list.append(option('', t`All games (${games.length})`));
      list.append(...games.map(game => option(game.id, game.label)));
      if (picked && games.some(game => game.id === picked)) list.value = picked;
      label.append(list);
      line.append(label, action(t('Upload to cloud'), () => onUpload(list.value ? [list.value] : games.map(game => game.id)), 'btn-primary'));
      body.append(line);
    }
    const saved = backups(cloud);
    if (!saved.length) body.append(el(document, 'p', 'card-hint', t('No backup yet. Choose a game above, or right-click it in the list, then “Upload to cloud”.')));
    for (const game of saved) {
      const box = el(document, 'section', 'cloud-game');
      box.append(el(document, 'h4', '', gameName(name(game.title), game.title) || t('Other files')));
      for (const item of game.list) {
        const row = el(document, 'div', 'cloud-row');
        const text = el(document, 'span', 'cloud-when', dateText(item.created_at, language));
        text.title = item.name || '';
        row.append(text, el(document, 'span', 'cloud-size', size(item.size_bytes)));
        // Only a GarlicTransfer backup says which saves it holds.
        const own = String(item.name || '').endsWith('.gsbackup') && game.title;
        const buttons = el(document, 'span', 'cloud-actions');
        if (own) buttons.append(action(t('Restore'), () => onRestore(item, game.title)));
        buttons.append(action(t('Save as a file'), () => onDownload(item)), action(t('Delete'), () => onDelete(item), 'cloud-delete'));
        row.append(buttons);
        if (item.description) row.append(el(document, 'p', 'card-hint cloud-note', item.description));
        if (!own) row.append(el(document, 'p', 'card-hint cloud-note', t('This file was added on the website. Download it, then open it with “Decrypt another save…”.')));
        box.append(row);
      }
      body.append(box);
    }
  }

  return { LIMIT, backups, used, gigabytes, dateText, gameName, reason, render };
});
