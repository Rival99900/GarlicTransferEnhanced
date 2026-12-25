// GarlicTransfer Enhanced 0.6.1: the pictures of the items in the Save Editor.
//
// Three sources, then the drawing of save_editor_icons when a file is missing:
//  1. the pictures the player added on this computer (one for each item name);
//  2. for Resident Evil, the 3D pictures of RE4-Remake-Save-Editor by distrix11
//     (MIT): original models, no file of a game. They were made for Resident
//     Evil 4; the other games use the ones that show the same thing;
//  3. for the other games, our own 3D pictures (see save_editor_models).
(function expose(root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.GarlicSaveEditorPictures = api;
})(typeof window !== 'undefined' ? window : null, function (root) {
  const icons = root?.GarlicSaveEditorIcons || require('./save_editor_icons.js');
  const models = root?.GarlicSaveEditorModels || require('./save_editor_models.js');
  const FOLDER = 'enhanced/items/';
  let game = '';
  let own = new Map<string, string>();

  // The first line whose words are in the name wins: [words, picture].
  const WEAPONS: [RegExp, string][] = [
    [/sawed-off/, 'sawed_off'], [/riot gun/, 'riot_gun'], [/skull shaker/, 'skull'], [/shotgun striker|^striker|syg-12/, 'striker'],
    [/w-?870|m1897|m3 shotgun|m37|990-tac|msbg|thor's hammer|^shotgun/, 'w870'], [/m21 shotgun/, 'sawed_off'],
    [/sentinel/, 'sentinel_nine'], [/punisher|b934|samurai edge/, 'punisher'], [/red9|broom hc/, 'red9'], [/blacktail ac/, 'blacktail_ac'], [/blacktail|^mup|infinite mup|usm-ai/, 'blacktail'], [/matilda|silencer 9|g18/, 'matilda'],
    [/handcannon|s\.t\.a\.k\.e|requiem$|m1851|redemption/, 'handcannon'], [/killer7|lightning hawk|44 mag|alligator/, 'killer7'], [/butterfly|sls 60|quickdraw|s&s m232/, 'butterfly'],
    [/chicago/, 'chicago'], [/le 5/, 'le5'], [/tmp|mq 11|ghost grudge/, 'tmp'], [/m1903|f2 rifle|classic 70/, 'm1903'], [/cqbr|wcx|dragoon|p19|gal$|stiri|clatter/, 'cqbr'], [/stingray|marksman/, 'stingray'],
    [/bolt thrower/, 'bolt_thrower'], [/crossbow/, 'crossbow'], [/\bbow\b/, 'krauser_bow'],
    [/rocket.*special|anti-tank/, 'rocket_special'], [/infinite.*rocket|rocket.*infinite/, 'rocket_infinite'], [/rocket launcher|rpg/, 'rocket'],
    [/sg-09|^handgun|handgun|albert|m19\b|jmb|m1911|lemi|v61/, 'sg09r'],
    [/fighting knife|survival knife/, 'knife_fighting'], [/kitchen|makeshift/, 'knife_kitchen'], [/boot knife/, 'knife_boot'], [/tactical knife|r\.i\.p/, 'knife_tactical'], [/primal/, 'knife_primal'], [/knife|mortal edge/, 'knife_combat'],
    [/flash ?grenade|flashbang|stun grenade/, 'grenade_flash'], [/heavy grenade|neuro grenade/, 'grenade_heavy'], [/grenade launcher/, 'm_launcher'], [/grenade/, 'grenade_hand'], [/^mine|attachable mine/, 'mine'], [/pipe bomb/, 'dynamite'],
  ];
  const GOODS: [RegExp, string][] = [
    [/recipe/, 'recipe'], [/handgun ammo/, 'ammo_handgun'], [/magnum ammo|mag ammo|12\.7x55|high-powered/, 'ammo_magnum'], [/shotgun (ammo|shells)/, 'ammo_shotgun'], [/(submachine|machine) gun ammo/, 'ammo_smg'], [/rifle ammo/, 'ammo_rifle'],
    [/bolts|blast arrows/, 'bolts'], [/explosive arrows/, 'arrows_explosive'], [/flash grenade|flashbang/, 'grenade_flash'], [/heavy grenade/, 'grenade_heavy'], [/grenade/, 'grenade_hand'],
    [/white chicken/, 'egg_white'], [/brown chicken/, 'egg_brown'], [/golden chicken/, 'egg_gold'], [/gunpowder|acid powder/, 'gunpowder'], [/resources \(l\)|metal scrap/, 'resources_l'], [/resources|scrap/, 'resources_s'], [/attachable mine/, 'mine'],
    [/\(g\+g\+g\)/, 'herb_ggg'], [/\(g\+g\+y\)/, 'herb_ggy'], [/\(g\+r\+y\)/, 'herb_gry'], [/\(g\+g\)/, 'herb_gg'], [/\(g\+r\)/, 'herb_gr'], [/\(g\+y\)/, 'herb_gy'], [/\(r\+y\)/, 'herb_ry'], [/green herb|^herb$|white sage/, 'herb_green'], [/red herb/, 'herb_red'], [/yellow herb/, 'herb_yellow'],
    [/first aid/, 'first_aid_spray'], [/bass|^fish|finest fish|waterway/, 'bass'], [/viper/, 'viper'], [/rhinoceros beetle/, 'beetle'],
    [/high-power scope|high magnification/, 'scope_hp'], [/biosensor/, 'scope_bio'], [/scope|dot sight/, 'scope'], [/laser sight/, 'laser'], [/red9 stock/, 'stock_red9'], [/tmp stock/, 'stock_tmp'], [/stock/, 'stock_matilda'],
    [/dirty pearl/, 'pendant_dirty'], [/pearl pendant/, 'pendant_pearl'], [/pocket watch|clock pendulum/, 'pocket_watch'], [/headdress/, 'headdress'], [/antique pipe|cigar/, 'pipe'], [/pearl bangle/, 'bangle_pearl'], [/gold bangle/, 'bangle_gold'],
    [/splendid bangle/, 'bangle_splendid'], [/elegant bangle/, 'bangle_elegant'], [/\bring$/, 'ring_ruby'], [/iluminados pendant/, 'pendant_illum'], [/^mirror/, 'mirror'], [/hourglass/, 'hourglass'], [/perfume/, 'perfume'], [/chessboard/, 'chessboard'], [/staff of|scepter/, 'staff'],
    [/scratched emerald/, 'gem_scratched'], [/ruby|red jewel/, 'gem_ruby'], [/emerald|green jewel/, 'gem_emerald'], [/sapphire|blue jewel/, 'gem_sapphire'], [/yellow (diamond|quartz)|sun quartz/, 'gem_yellow'], [/alexandrite/, 'gem_alexandrite'], [/red beryl/, 'gem_red_beryl'], [/velvet blue/, 'gem_velvet'],
    [/gold bar \(l\)/, 'bar_l'], [/gold bar/, 'gold_bar'], [/gold ingot|rare metal/, 'ingot'], [/idol/, 'idol'], [/compass/, 'compass'], [/justitia/, 'justitia'], [/crystal ore|large crystal|crystal fragment|vivianite|purifying crystal/, 'ore'], [/ornate beetle/, 'ornate_beetle'],
    [/false eye|maroon eye|azure eye/, 'eye'], [/monocle/, 'monocle'], [/lip rouge|lipstick/, 'lip_rouge'], [/camera|film/, 'camera'], [/ticket/, 'ticket'], [/^elegant mask|gold mask|mask of/, 'mask'], [/flagon/, 'flagon'], [/butterfly lamp/, 'butterfly_lamp'], [/crown/, 'crown'], [/lynx/, 'lynx'],
    [/extravagant clock/, 'clock'], [/chalice|goblet/, 'chalice'], [/necklace/, 'necklace'], [/hexagonal emblem/, 'emblem_hex'], [/insignia key/, 'insignia_key'], [/salazar family/, 'insignia_gold'], [/church insignia/, 'insignia_silver'], [/halo wheel/, 'halo_wheel'], [/lantern/, 'lantern'],
    [/level 1|west wing keycard|keycard \(blue\)/, 'keycard_1'], [/level 2|east wing keycard|keycard \(red\)/, 'keycard_2'], [/level 3/, 'keycard_3'], [/key ?card|id card|wristband/, 'keycard_1'], [/marble|ball$/, 'marble'], [/wrench/, 'wrench'], [/lion head/, 'head_lion'], [/goat head/, 'head_goat'], [/serpent head/, 'head_serpent'],
    [/blasphemer/, 'head_blasph'], [/apostate/, 'head_apost'], [/\b(cog|gear)\b/, 'cog'], [/dynamite|explosive [ab]$|time bomb/, 'dynamite'], [/crank|jack handle/, 'crank'], [/hexagon piece a/, 'hex_a'], [/hexagon piece b/, 'hex_b'], [/hexagon piece c/, 'hex_c'],
    [/golden sword/, 'sword_gold'], [/iron sword/, 'sword_iron'], [/bloodied sword/, 'sword_blood'], [/rusted sword/, 'sword_rust'], [/stone a$/, 'litho_a'], [/stone b$/, 'litho_b'], [/stone c$/, 'litho_c'], [/stone d$/, 'litho_d'], [/boat fuel|gas can|fuel/, 'boat_fuel'],
    [/cubic device/, 'cubic_device'], [/unicorn horn/, 'unicorn_horn'], [/blue dial|handwheel|valve handle|round handle|well wheel/, 'blue_dial'], [/silver token/, 'token_silver'], [/gold token|\bcoin/, 'token_gold'], [/planks|wooden boards/, 'planks'],
    [/bunch of keys/, 'key_bunch'], [/dungeon key|iron key/, 'key_iron'], [/wayshrine|old key/, 'key_rust'], [/scooter|car key|truck key|boat key|helicopter key|forklift key/, 'key_scooter'], [/lodge key/, 'key_lodge'], [/small key|silver key|locker key/, 'key_steel'], [/\bkey\b/, 'key_brass'],
    [/body armor/, 'armor'], [/\bmap\b|floor plan/, 'map'], [/case upgrade|hip pouch|supply case|slot expansion/, 'case_upgrade'], [/case: silver/, 'case_silver'], [/case: (black|carbon)/, 'case_black'], [/case: leather/, 'case_leather'], [/case: gold/, 'case_gold'], [/case: classic|briefcase/, 'case_classic'],
    [/rocket launcher/, 'rocket_special'], [/photo|report|manual|memo|orders|proposal|notebook|secrets of|essence of/, 'recipe'],
  ];

  // Function = Slug
  // The same name written in another way (case, accents, spaces, brackets).
  function slug(name) {
    return String(name || '').normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '_').replace(/^_|_$/g, '');
  }

  // Function = Bundled Picture
  function bundled(item, id = game) {
    if (!id.startsWith('resident-evil')) return id ? models.modelOf(item, id) : '';
    const name = String(item.name || '').toLowerCase();
    if (item.category === 'Charms') {
      // Each figure keeps the same charm.
      let sum = 0;
      for (const letter of name) sum = (sum * 31 + letter.charCodeAt(0)) >>> 0;
      return `charm_${sum % 12}`;
    }
    const weapon = /^(weapons|throwables)$/i.test(item.category || '') || (item.category === 'Shadows of Rose' && !/ammo/.test(name));
    const find = list => list.find(([words]) => words.test(name));
    return (weapon ? find(WEAPONS) || find(GOODS) : find(GOODS))?.[1] || models.modernOf(item);
  }

  // Function = Picture Of
  // Where the picture of an item is, or nothing.
  function pictureOf(item) {
    const added = own.get(slug(item.name));
    if (added) return added;
    // Bloodborne: the editor names the picture (from Bloodborne Save Editor Enhanced).
    const name = item.picture || bundled(item);
    return name ? `${FOLDER}${name}.webp` : '';
  }

  // Function = Art
  // The picture of an item, or its drawing.
  function art(document, item) {
    const kind = icons.iconOf(item);
    const source = pictureOf(item);
    if (!source) return icons.icon(document, kind);
    const image = document.createElement('img');
    image.className = 'se-picture';
    image.alt = '';
    image.decoding = 'async';
    image.draggable = false;
    image.addEventListener('error', () => image.replaceWith(icons.icon(document, kind)), { once: true });
    image.src = source;
    return image;
  }

  // Function = Use Game
  // The game on the screen, and the pictures the player added for it.
  function useGame(id, pictures: Record<string, string> = {}) {
    game = id;
    own = new Map(Object.entries(pictures));
  }

  return { art, bundled, pictureOf, slug, useGame, count: () => own.size, isFor: id => game === id };
});
