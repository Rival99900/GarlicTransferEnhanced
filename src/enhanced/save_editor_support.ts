// Save Editor: the people behind the editors, at the bottom of the list of
// games (0.6.3). Each button opens the page of the person it names: the money
// goes to that person, and never through this app.
(function (root, factory) {
  const api = factory(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.GarlicSaveEditorSupport = api;
})(typeof window !== 'undefined' ? window : globalThis, function (root) {
  'use strict';

  function t(value, ...values) { return root.GarlicI18n ? root.GarlicI18n.t(value, ...values) : (value.raw ? String.raw({ raw: value }, ...values) : value); }

  function el(document, tag, className = '', text = '') {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text) node.textContent = text;
    return node;
  }

  // The addresses are in project.rs (support_link): the window only sends an id.
  // [name, what this person made, accent, [[id, name of the button]...]]
  const people = () => [
    { name: 'Rival960', accent: '#e05c6b', main: true, made: t('GarlicTransfer Enhanced, this page and the editors marked “Our own editor”.'), pages: [['rival960', 'Ko-fi']] },
    { name: 'earthonion', accent: '#4aa3df', made: t('GarlicTransfer, the app this one is built on, and GarlicSaves, which decrypts your saves.'), pages: [['earthonion', 'Ko-fi']] },
    { name: 'Noxde', accent: '#c9a75d', made: t('The Bloodborne save editor ours comes from.'), pages: [['noxde', 'Ko-fi']] },
    { name: 'bucanero', accent: '#58b57a', made: t('Apollo, and the save patches the God of War III and Resident Evil editors learned from.'), pages: [['bucanero-patreon', 'Patreon'], ['bucanero-paypal', 'PayPal']] },
    { name: 'NotHGM', accent: '#e58b4a', made: t('Save Garage, the original GTA VI editor. This is its own support page.'), pages: [['nothgm', t('Support page')]] },
  ];

  // They have no donation page: their work is on GitHub, where a star helps.
  const THANKS = [
    ['alfizari', 'Dark Souls, Sekiro, Elden Ring, Nightreign'], ['sekhnat', "Demon's Souls"], ['ThisIsAkill', 'Sekiro'], ['Argagaes', 'Bloodborne'],
    ['ltkien0105', 'Black Myth: Wukong'], ['gundamff', 'Phantom Blade Zero'], ['qry6868', 'Phantom Blade Zero'], ['distrix11', 'Resident Evil'], ['kvasszn', 'Resident Evil'],
    ['SirCabby', 'Resident Evil 0, 4 (2005), 5, 6'], ['DanCarrillo11', 'Resident Evil HD, 4 (2005), 5, 6'], ['wwlckr', 'Resident Evil HD'], ['shinneider', 'Resident Evil 5'], ['uhTrance', 'Resident Evil 5'], ['lightningdotnet', 'Resident Evil 6'],
  ];

  // Function = Support View
  function view(document, api) {
    const box = el(document, 'section', 'se-support');
    const status = el(document, 'p', 'se-error se-support-status');
    status.setAttribute('role', 'status');
    status.hidden = true;
    const open = async (button, run) => {
      button.disabled = true;
      status.hidden = true;
      try { await run(); } catch (error) {
        status.textContent = t`Could not open the link: ${error.message}`;
        status.hidden = false;
      } finally { button.disabled = false; }
    };
    const head = el(document, 'header', 'se-support-head');
    head.append(el(document, 'h3', '', t('Support the people behind the editors')),
      el(document, 'p', 'card-hint', t('Everything here is free. If an editor saved you hours, you can thank the person who made it: each button opens the page of that person.')));
    const grid = el(document, 'div', 'se-support-grid');
    for (const person of people()) {
      const card = el(document, 'article', `se-support-card${person.main ? ' se-support-main' : ''}`);
      card.style.setProperty('--se-accent', person.accent);
      const badge = el(document, 'span', 'se-support-badge', person.name[0].toUpperCase());
      badge.setAttribute('aria-hidden', 'true');
      const text = el(document, 'div', 'se-support-text');
      const name = el(document, 'strong', '', person.name);
      name.dataset.i18nSkip = '';
      text.append(name, el(document, 'span', 'se-support-made', person.made));
      const row = el(document, 'div', 'se-support-links');
      for (const [id, label] of person.pages) {
        const button = el(document, 'button', person.main ? 'btn-primary' : '', label);
        button.type = 'button';
        button.dataset.support = id;
        button.setAttribute('aria-label', `${person.name}, ${label}`);
        button.addEventListener('click', () => { void open(button, () => api.openSupport?.(id)); });
        row.append(button);
      }
      card.append(badge, text, row);
      grid.append(card);
    }
    const thanks = el(document, 'p', 'card-hint se-support-thanks', t('Thanks also to, on GitHub:'));
    THANKS.forEach(([name, games], index) => {
      const link = el(document, 'button', 'link-button', name);
      link.type = 'button';
      link.title = games;
      link.dataset.i18nSkip = '';
      link.addEventListener('click', () => { void open(link, () => api.openLink?.(`https://github.com/${name}`)); });
      thanks.append(index ? ', ' : ' ', link);
    });
    box.append(head, grid, thanks, status);
    return box;
  }

  return { view, people, THANKS };
});
