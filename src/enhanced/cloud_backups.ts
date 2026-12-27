// The "Cloud backups" card of the Library: the backups that GarlicSaves keeps for
// Priority Queue members, the space they take, and what can be done with each.
// GarlicTransfer (0.4.32) has the upload and the restore in the right-click menu
// of a game; this card shows every backup, also of games no longer on this PC.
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
  const gigabytes = bytes => (bytes / 1e9).toFixed(bytes < 1e10 ? 2 : 1);

  // Function = Date Text
  function dateText(value, language) {
    const date = new Date(value);
    if (!Number.isFinite(date.getTime())) return '';
    try { return new Intl.DateTimeFormat(language || undefined, { dateStyle: 'medium', timeStyle: 'short' }).format(date); }
    catch { return date.toISOString().slice(0, 16).replace('T', ' '); }
  }

  // Function = Render
  // cloud: the answer of GarlicSaves, or null when this installation is not
  // signed in or GarlicSaves has no cloud for it: then the card stays away.
  function render(card, cloud, { t, size, name, language, busy, onRestore, onDelete, onPlans }) {
    const document = card.ownerDocument;
    card.hidden = !cloud;
    const body = card.querySelector('.cloud-body');
    body.replaceChildren();
    if (!cloud) return;
    if (cloud.write !== true) {
      const line = el(document, 'div', 'cloud-offer');
      const plans = el(document, 'button', '', t('See the plans'));
      plans.type = 'button';
      plans.addEventListener('click', onPlans);
      line.append(el(document, 'p', 'card-hint', t('Members of the GarlicSaves Priority Queue get 25 GB to keep their encrypted saves online, even without PlayStation Plus.')), plans);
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
    space.append(el(document, 'span', '', t`${gigabytes(total)} of 25 GB used`), bar);
    body.append(space);
    const games = backups(cloud);
    if (!games.length) body.append(el(document, 'p', 'card-hint', t('No backup yet. Right-click a game or a save in the list, then choose “Upload to cloud”.')));
    for (const game of games) {
      const box = el(document, 'section', 'cloud-game');
      const head = el(document, 'h4', '', name(game.title) || game.title || t('Other files'));
      if (game.title && head.textContent !== game.title) head.append(' ', el(document, 'small', '', game.title));
      box.append(head);
      for (const item of game.list) {
        const row = el(document, 'div', 'cloud-row');
        const text = el(document, 'span', 'cloud-when', dateText(item.created_at, language));
        text.title = item.name || '';
        row.append(text, el(document, 'span', 'cloud-size', size(item.size_bytes)));
        // Only a GarlicTransfer backup says which saves it holds.
        const own = String(item.name || '').endsWith('.gsbackup') && game.title;
        for (const [label, className, run] of [...(own ? [[t('Restore'), '', onRestore]] : []), [t('Delete'), 'cloud-delete', onDelete]]) {
          const button = el(document, 'button', className, label);
          button.type = 'button';
          button.disabled = busy;
          button.addEventListener('click', () => run(item, game.title));
          row.append(button);
        }
        if (!own) row.append(el(document, 'p', 'card-hint cloud-note', t('This file was not made by GarlicTransfer: download it from the GarlicSaves website.')));
        box.append(row);
      }
      body.append(box);
    }
  }

  return { LIMIT, backups, used, gigabytes, dateText, render };
});
