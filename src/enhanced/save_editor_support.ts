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
  // { name, login: the GitHub name, made: what this person made, accent, pages: [[id, name of the button]...] }
  const people = () => [
    { name: 'Rival960', login: 'Rival99900', accent: '#e05c6b', main: true, made: t('GarlicTransfer Enhanced, this page and the editors marked “Our own editor”.'), pages: [['rival960', 'Ko-fi']] },
    { name: 'earthonion', accent: '#4aa3df', made: t('GarlicTransfer, the app this one is built on, and GarlicSaves, which decrypts your saves.'), pages: [['earthonion', 'Ko-fi']] },
    { name: 'Noxde', accent: '#c9a75d', made: t('The Bloodborne save editor ours comes from.'), pages: [['noxde', 'Ko-fi']] },
    { name: 'bucanero', accent: '#58b57a', made: t('Apollo, and the save patches the GTA V, Need for Speed, God of War III and Resident Evil editors learned from.'), pages: [['bucanero-patreon', 'Patreon'], ['bucanero-paypal', 'PayPal']] },
    { name: 'NotHGM', accent: '#e58b4a', made: t('Save Garage, the original GTA VI editor. This is its own support page.'), pages: [['nothgm', t('Support page')]] },
  ];

  // They have no donation page: their work is on GitHub, where a star helps.
  // [the games, [the people]], in the order of the list of games.
  const THANKS: [string, string[]][] = [
    ['Crimson Desert', ['geonuz', 'AgentKush']],
    ['Kingdom Hearts III', ['thirteenth-order', 'Xeeynamo']],
    ['Dragon Quest III HD-2D Remake', ['KodywithaK']],
    ['Aliens: Fireteam Elite 1, 2', ['gurudennis']],
    ['Detroit: Become Human', ['pancaje', 'BouncingElf10']],
    ['Dragon Ball: Sparking! ZERO', ['DragonBallZLeague']],
    ['Clair Obscur: Expedition 33', ['Infarctus', 'Lucasifium']],
    ['Ghost of Tsushima, Ghost of Yōtei', ['KOVRlN', 'Lucasifium']],
    ['Dying Light 1, 2, The Beast', ['Skeltx', 'Marcel-TO', 'Lucasifium']],
    ["Marvel's Midnight Suns", ['k0pernikus', 'Lucasifium']],
    ['Satisfactory', ['etothepii4', 'GreyHak', 'Lucasifium']],
    ["Marvel's Spider-Man 1, Miles Morales, 2", ['Tkachov']],
    ['Forza Horizon 5', ['DVS-code', 'bluemanos']],
    ['Solo Leveling: ARISE OVERDRIVE', ['GlitchedAdi', 'aliend2', 'alfizari']],
    ['Kingdom Come: Deliverance I, II', ['Juanen47', 'Mizkii', 'pryans', 'tristanjahier']],
    ['Palworld', ['cheahjs', 'deafdudecomputers', 'uitok', 'oMaN-Rod']],
    ['Monster Hunter Rise', ['ChevalGrand', 'Synthlight', 'NoswalDev', 'wwylele', 'alphazolam']],
    ['Dragon Ball Z: Kakarot', ['DeusGladiorum']],
    ['Dragon Ball Xenoverse 1, 2', ['LazyBone152', 'bawsdeep', 'bucanero']],
    ['Immortals Fenyx Rising', ['comradesean']],
    ['Bloodborne', ['Argagaes']],
    ["Demon's Souls", ['sekhnat', 'alfizari']],
    ['Dark Souls I, II, III', ['alfizari', 'Nordgaren', 'pseudostripy', 'JKAnderson']],
    ['Sekiro', ['alfizari', 'ThisIsAkill']],
    ['Elden Ring, Nightreign', ['alfizari']],
    ['Black Myth: Wukong', ['ltkien0105', 'CH4M0D']],
    ['Phantom Blade Zero', ['gundamff', 'qry6868']],
    ['Wuchang: Fallen Feathers', ['mattdavida']],
    ["Assassin's Creed", ['comradesean', 'TpRedNinja', 'weicongx', 'linzhouyu', 'Necroarcano', 'Jenari-Dev']],
    ['Hogwarts Legacy', ['falker47', 'kream0', 'Malin001', 'topche-katt']],
    ['7 Days to Die', ['Karlovsky120', 'gamerpaddy', 'RussDev7', 'Insanity404']],
    ['God of War', ['SkillerCMP', 'sterben-Dev10']],
    ['Resident Evil 0, HD, 4 (2005), 5, 6', ['SirCabby', 'DanCarrillo11', 'wwlckr', 'shinneider', 'uhTrance', 'lightningdotnet']],
    ['Resident Evil Code: Veronica X', ['AshfordFamily', 'IntelOrca']],
    ['Resident Evil 2, 3, 4, 7, Village, Requiem', ['distrix11', 'kvasszn', 'IntelOrca', 'Synthlight', 'Dekirai', 'pptt0778-boop', 'unknownv2']],
    ['Devil May Cry 1, 2, 3, 4', ['joaovitorbf', 'RyudoSynbios', 'serpentiem', 'xaM9I4uk', 'bucanero']],
    ['The Witcher 3', ['awarebayes', 'Atvaark', 'tmentink', 'ehguo']],
    ['GTA V', ['nikankad', 'bucanero']],
    ['Need for Speed', ['bucanero']],
    ['GTA: The Trilogy', ['clokyyyy']],
    ['GarlicTransfer iOS', ['jxzvyy']],
  ];

  // Function = Avatar
  // The GitHub picture of a person, in a circle. It ships with the app (56 or
  // 112 px WebP in enhanced/people): opening this page contacts nobody. The
  // first letter stays when a picture is missing.
  function avatar(document, login, name) {
    const badge = el(document, 'span', 'se-avatar');
    badge.setAttribute('aria-hidden', 'true');
    const picture = document.createElement('img');
    picture.alt = '';
    picture.loading = 'lazy';
    picture.decoding = 'async';
    picture.addEventListener('error', () => { badge.textContent = name[0].toUpperCase(); });
    picture.src = `enhanced/people/${login.toLowerCase()}.webp`;
    badge.append(picture);
    return badge;
  }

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
      const login = person.login || person.name;
      const name = el(document, 'button', 'se-support-person');
      name.type = 'button';
      name.title = `github.com/${login}`;
      name.dataset.i18nSkip = '';
      name.append(el(document, 'strong', '', person.name), el(document, 'span', '', `@${login}`));
      name.addEventListener('click', () => { void open(name, () => api.openLink?.(`https://github.com/${login}`)); });
      const made = el(document, 'p', 'se-support-made', person.made);
      const row = el(document, 'div', 'se-support-links');
      for (const [id, label] of person.pages) {
        const button = el(document, 'button', person.main ? 'btn-primary' : '', label);
        button.type = 'button';
        button.dataset.support = id;
        button.setAttribute('aria-label', `${person.name}, ${label}`);
        button.addEventListener('click', () => { void open(button, () => api.openSupport?.(id)); });
        row.append(button);
      }
      card.append(avatar(document, login, person.name), name, made, row);
      grid.append(card);
    }
    const thanks = el(document, 'section', 'se-support-thanks');
    thanks.append(el(document, 'h4', '', t('Thanks also to, on GitHub:')), el(document, 'p', 'card-hint', t('Their open-source work taught our editors a lot. A star on their project is a thank you too.')));
    const list = el(document, 'dl', 'se-support-games');
    for (const [games, names] of THANKS) {
      const row = el(document, 'div', 'se-support-game');
      const title = el(document, 'dt', '', games);
      const people = el(document, 'dd');
      title.dataset.i18nSkip = '';
      people.dataset.i18nSkip = '';
      for (const name of names) {
        const link = el(document, 'button', 'se-support-name');
        link.append(avatar(document, name, name), el(document, 'span', '', name));
        link.type = 'button';
        link.title = `github.com/${name}`;
        link.addEventListener('click', () => { void open(link, () => api.openLink?.(`https://github.com/${name}`)); });
        people.append(link);
      }
      row.append(title, people);
      list.append(row);
    }
    thanks.append(list);
    box.append(head, grid, thanks, status);
    return box;
  }

  return { view, people, THANKS };
});
