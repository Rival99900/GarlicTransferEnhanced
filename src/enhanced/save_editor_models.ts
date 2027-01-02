// GarlicTransfer Enhanced 0.6.1: which of our own 3D pictures shows an item.
//
// The pictures (enhanced/items/m_*.webp) are drawn by tools/item-pictures from
// models made for this app: a sword, a ring with a red stone, a gourd... They
// show what an item is, not the picture of the game. A name is read word by
// word: the first line that matches wins.
(function expose(root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  if (root) root.GarlicSaveEditorModels = api;
})(typeof window !== 'undefined' ? window : null, function (root) {
  const icons = root?.GarlicSaveEditorIcons || require('./save_editor_icons.js');
  type Rule = [RegExp, string | ((name: string) => string)];

  // ── Colours ──
  const COLOURS: [RegExp, string][] = [
    [/\(red\)/, 'red'], [/\(blue\)/, 'blue'], [/\(yellow\)/, 'yellow'], [/\(green\)/, 'green'],
    [/fire|flame|lava|burn|magma|volcan|\bred\b|crimson|scarlet|ruby|blood|bleed|chaos|ember|heat|scorch|sear|warm|smolder|rouge|rosso|charr|fiery|demon|rose\b/, 'red'],
    [/frost|\bice\b|cold|snow|\bblue|magic|glintstone|moon|crystal|azure|sapphire|cerulean|focus|\blake|carian|cryst|freez|chill|rime|water|mercury|intelligen|\bmind|tide|sea\b|cool/, 'blue'],
    [/poison|\brot\b|rotten|green|jade|verdant|toxic|emerald|acid|spider|plague|moss|forest|wood grain|life|venom|viper|serpent/, 'green'],
    [/light|gold|\bsun|holy|sacred|thunder|yellow|bolt|electr|erdtree|divine|bless|amber|faith|glow|star|grace|elec\b/, 'yellow'],
    [/dark|\bhex|death|abyss|shadow|curse|ghost|purple|violet|sleep|soporific|hollow|deep\b|night|madding|frenz|black|dusk|soul/, 'purple'],
    [/white|pale|bone|silver|clear|pearl|snow|fog|wind/, 'white'],
  ];
  function colour(name, among, standard) {
    const found = COLOURS.find(([word, value]) => among.includes(value) && word.test(name));
    return found ? found[1] : standard;
  }
  /** A picture that exists in several colours. */
  const tinted = (start: string, colours: Record<string, string>, standard: string) => (name: string) => `${start}${colours[colour(name, Object.keys(colours), '')] ?? standard}`;
  const POTION = tinted('m_potion_', { red: 'red', blue: 'blue', green: 'green', yellow: 'yellow', purple: 'purple' }, 'dark');
  const VIAL = tinted('m_vial', { blue: '_blue', green: '_green', yellow: '' }, '');
  const RING = tinted('m_ring_', { red: 'red', blue: 'blue', green: 'green', yellow: 'yellow', purple: 'purple', white: 'white' }, 'gold');
  const TALISMAN = tinted('m_talisman', { red: '_red', blue: '_blue', green: '_green', yellow: '' }, '');
  const GEM = tinted('m_gem_', { red: 'red', blue: 'blue', green: 'green', yellow: 'yellow', purple: 'purple', white: 'white' }, 'white');
  const TEAR = tinted('m_tear_', { red: 'red', blue: 'blue', green: 'green', yellow: 'gold', purple: 'purple' }, 'purple');
  const POT = tinted('m_urn_', { blue: 'blue', yellow: 'yellow', green: 'green', red: 'red', white: 'white' }, 'white');
  const POWDER = tinted('m_powder', { red: '_red', blue: '_blue', green: '_green' }, '');
  const SHARD = tinted('m_shard', { red: '_red', blue: '_blue', green: '_green', yellow: '_gold', purple: '_dark' }, '');
  const CHUNK = tinted('m_chunk', { red: '_red', blue: '_blue', green: '_green', yellow: '_gold' }, '');
  const SOUL = tinted('m_soul', { red: '_red', blue: '_blue', green: '_green', yellow: '_gold', purple: '_purple' }, '');
  const ARROW = tinted('m_arrow', { red: '_fire', blue: '_magic', green: '_poison', yellow: '_light' }, '');
  const SWORD = tinted('m_sword', { red: '_fire', blue: '_frost', yellow: '_gold', purple: '_dark' }, '');
  const BOOK = tinted('m_book', { blue: '_blue', green: '_green' }, '');
  const DUST = tinted('m_dust', { red: '_red', blue: '_blue', yellow: '_gold' }, '');
  const PEARL = tinted('m_pearl', { red: '_red', blue: '_blue', green: '_green', yellow: '_gold' }, '');
  const FLOWER = tinted('m_flower_', { red: 'red', blue: 'blue', yellow: 'yellow', white: 'white', purple: 'purple' }, 'white');

  // ── Weapons ──
  const WEAPONS: Rule[] = [
    [/unarmed/, 'm_knuckles'], [/torch|candle|tinder/, 'm_torch'], [/binocular|telescope/, 'm_lens'],
    // Shields first: "Hornshield", "Crest Shield".
    [/greatshield|tower ?shield|door|havel|shield of|golem|visage|epitaph.*shield|ant's skull|turtle shell/, 'm_shield_great'], [/buckler|parma|targe|small|roundshield|rickety|cracked|plank|leather shield|rotshield/, 'm_shield_small'],
    [/shield(?! spear)|aegis/, name => (/red|blood|flame|fire|crimson|thorn|rose/.test(name) ? 'm_shield_red' : 'm_shield')],
    // Bows and what they shoot.
    [/greatbow|gough|golem greatbow|lion greatbow/, 'm_greatbow'], [/crossbow|arbalest|ballista|avelyn|sniper(?! bolt)/, 'm_crossbow'], [/cannon/, name => (/gold/.test(name) ? 'm_cannon_gold' : 'm_cannon')],
    [/\bbolt$|bolt\b(?!.*(gransax|throw))/, 'm_bolt'], [/\barrow\b/, ARROW], [/bow\b|pharis/, 'm_bow'],
    // The staffs of the Monkey King, before the staffs of the mages.
    [/jingu|bronze cloud|bronze.*staff$|ruyi|ocean/, 'm_staff_red'], [/kang-jin|cyan staff|loong(?! trident).*(staff|deluge)|loongwreathe|serpents? staff|twin serpents|dragon.*staff/, name => (/jade|twin|kang|cyan|serpent/.test(name) ? 'm_staff_jade' : 'm_staff_loong')],
    [/spikeshaft|rat sage|wind bear|bishui|beast staff|chitin/, 'm_staff_spiked'], [/centipede|spider celestial|fuban/, 'm_staff_shell'], [/willow|wood.*staff|kkabi/, 'm_staff_wood'], [/cloud-patterned|dark iron|blazing karma|nose staff/, 'm_staff_stone'], [/tri-point|double-edged spear/, 'm_tripoint'],
    // Magic.
    [/talisman|seal\b|canvas/, 'm_paper_talisman'], [/chime|bell(vine)?\b/, 'm_bell_hand'], [/pyromancy|\bflame$|dark hand/, 'm_fire'], [/catalyst|staff|scepter|sceptre|crozier|regalia of/, 'm_catalyst'],
    // Blades with a name of their own.
    [/chikage|katana|uchigatana|iaito|washing pole|nagakiba|moonveil|murakumo|rivers of blood|hand of malenia|dragonscale blade|meteoric ore|serpentbone|hwando|chaos blade|darkdrift|bloodlust|black blade|onikiri|frayed|berserker blade|manslayer|blacksteel|wakizashi|great katana|dragon-hunter|star-lined|sanguine(?!.*(twin|reach))/, 'm_katana'],
    [/twinblade|twin ?blade|gargoyle's (black blades|twin)|dual.?blade|stone twin|rose of ariandel|sanguine twin|poleblade|peeler|euporia|twin blades/, 'm_twinblade'],
    [/scissor|parting hooks|hookclaw|hook swords/, 'm_hooks'], [/saw|cutter|chainsaw|ghiza/, 'm_saw'], [/chakram|charkram|cirque|seamless|ringblade|discus|wheel/, 'm_chakram'], [/\bfan\b/, 'm_fan'], [/pipa/, 'm_pipa'],
    [/chain sickle/, 'm_sickle'], [/scythe|reap|sickle|loretta's war/, 'm_scythe'], [/whip|urumi|hoslow|thorned|snake sword|braid|spider's silk|witch's locks|notched/, 'm_whip'], [/flail|morning ?star|iron ball|bastard's stars|family heads|chain/, 'm_flail'],
    [/halberd|lucerne|poleaxe|guandao|gavel pole|crescent axe|commander's standard|war banner|preacher|sword lance/, 'm_halberd'], [/glaive|naginata|partizan|crescent (moon|blade)|billhook|ripple|torchpole|reach\b|spitfrog|dismounter|spontoon/, 'm_glaive'],
    [/trident|fork|bident|plow|pitchfork|candlestick|girandole|candlestand|catch pole|rib-rake/, 'm_trident'], [/lance|silver knight spear|gransax|siluria|gran?t rider|drill|pile bunker/, 'm_lance'], [/spear|pike|javelin|harpoon|partisan|winged|stinger|serpent-hunter|skewer|umbrella|treespear|helice/, 'm_spear'],
    [/rapier|estoc|needle|epee|stiletto|breaker|ricard|antspur|espada|quills|rogier/, 'm_rapier'],
    [/knives|kunai|dart/, 'm_knives'], [/kukri|shotel|harpe|wakiza|scorpion|parrying|manikin|corvian|reduvia|kris|fang|falx|bent blade|crow talons|mantis/, 'm_dagger_curved'], [/dagger|knife|dirk|sai\b|misericorde|misricorde|main-gauche|blade of calling|cinquedea|tanto|godskin stitcher|tracer|ghost blade|hawk's talon|blade of mercy|bayonet|lamina|death's poker|stitcher/, 'm_dagger'],
    [/scimitar|falchion|sabre|saber|curved|warblade|mandible|shamshir|carthus|painting|exile|grossmesser|monk's flameblade|magma blade|flowing|nox flowing|dismemberer|machete|horsehoof|seven|wing of astel/, 'm_curved'],
    [/greataxe|great axe|dual axes|butcher|longhaft|demon's greataxe/, 'm_greataxe'], [/axe|cleaver|tomahawk|hatchet|jawbone|anchor|pick\b/, 'm_axe'],
    [/greathammer|great hammer|great club|giant-crusher|smough|demon.*hammer|golem's halberd|great stars|electric hammer|mallet|war ?hammer|hammer|maul|crusher|pickaxe|great mace|envoy|shovel|soldering|ladle/, 'm_hammer'], [/club|great wood|dragon tooth|bone smasher|branch|meat|beast claw greathammer|curved.*club|clinging bone/, 'm_club'], [/mace|baton|wrench|blunt|coil rod|scepter|rod\b|warpick|pipe|monk's.*mace|varr|sunflower|jaw\b/, 'm_mace'],
    [/claw|talon|raptor|bloodhound claws|katar|pata\b|warhawk/, 'm_claws'], [/fist|caestus|cestus|knuckle|hand\b|finger|star fist|dryleaf|footwork|arts$|arm\b|prosthesis|flying guillotine/, 'm_knuckles'],
    // Swords, by size.
    [/broken|straight sword hilt|sword hilt|rusted|ruined|jagged|sword handle/, 'm_sword_broken'],
    [/ultra|colossal|zweihander|fume|smelter|demon great|great machete|dragon king's cragblade|ruins|grafted blade|watchdog|starscourge|maliketh|profaned|yhorm|cathedral knight|lead|god(slayer|frey)|dragon ?slayer greats|black knight greats|juggernaut|infernal|armybreaker|great turtle|transform|acid great|troll/, 'm_colossal'],
    [/greatsword|great sword|claymore|bastard|flamberge|onyx|storm ruler|blasphemous|milady|lizard|banished|black knight sword|forked|helphen|inseparable|eclipse|knight's great|stormswords|wraithblade|blackblade/, 'm_greatsword'],
    [/sword|blade|brandt|loyce|regalia|server|eleonora|grant|scar|seeker|purple|aureate|sanguine|oriole|edge|steel|chaos|shadow|guang|mo qie|treasure|demon cut/, SWORD],
  ];
  const BY_KIND = { sword: 'm_sword', dagger: 'm_dagger', thrust: 'm_rapier', curved: 'm_curved', axe: 'm_axe', hammer: 'm_mace', fist: 'm_knuckles', polearm: 'm_halberd', spear: 'm_spear', bow: 'm_bow', crossbow: 'm_crossbow', catalyst: 'm_catalyst', shield: 'm_shield', bomb: 'm_bomb', rifle: 'm_cannon', pistol: 'm_cannon' };

  // ── Armour ──
  const ARMOUR: Record<string, Rule[]> = {
    head: [[/crown|circlet|tiara|diadem/, 'm_crown'], [/hood|veil|cowl|shroud|bandan|headwrap|wrappings?|turban|scarf|cloth|blindfold/, 'm_hood'], [/plague|insect|\bhat\b|straw|tricorn|kasa|cap\b|headband|old headgear/, 'm_hat'],
      [/wolf|beast|lion|bear|\bdog|fox|cat\b|weasel|snout|rat\b|hyena|boar|monkey|imp|alidoro|reindeer|horn/, 'm_mask_beast'], [/gold.*mask|mask of (fury|outrage|father|mother|child)|bull king/, 'm_mask_gold'], [/mask|visage|glasses|face|see no evil|skull|head\b|nose|emerald/, 'm_mask'], [/plume|knight|captain|elite|king|lion|drake|loong|feng/, 'm_helm_plume']],
    body: [[/gold|feng|suozi|sun(light)?|loong|dragon|bull king|erdtree|great sage/, 'm_lamellar_gold'], [/scale|shan wen|lamellar|samurai|eastern|qiang|ronin|bronze|iron-tough|insect|yaksha|oriental|galeguard|coiling|guan yu|prince/, 'm_lamellar'],
      [/robe|gown|dress|garb|vest|shirt|mantle|battlerobe|coat|cape|cloak|cloth|surgeon|lady|alchemist|pilgrim|loincloth/, name => (/red|crimson|scarlet|bronze|embroidered|serpentscale|blood|fire|flame|prince/.test(name) ? 'm_robe_red' : 'm_robe')], [/leather|tunic|jacket|rags|jerkin|hunter|thief|garment|attire|stalker|worker|traveler|chain|costume|hide/, 'm_tunic']],
    arms: [[/bracer|bracelet|cuff|armguard|wrist|armlet|bangle|beads|arm ?guard/, 'm_bracer'], [/glove|wrap|leather|manchette|cloth|sleeve|hand\b/, 'm_glove']],
    legs: [[/skirt|waistcloth|loincloth|robe|kilt/, 'm_skirt'], [/trousers|pants|hose|breeches|legwrap|leggings of|tights/, 'm_trousers'], [/boots|shoes|gaiters|sandal|buskins|cloudtreaders|heel|leather/, 'm_boots']],
  };
  const ARMOUR_USUAL = { head: 'm_helm', body: 'm_plate', arms: 'm_gauntlet', legs: 'm_greaves' };

  // ── Spells ──
  const SPELLS: Rule[] = [
    [/lightning|thunder|bolt|sunlight (spear|blade)|dragonbolt/, name => (/red|death|fortissax/.test(name) ? 'm_lightning_red' : 'm_lightning')], [/heal|replenish|recover|soothing|bountiful|cure|caress|regenerat|blessing|warmth|med heal|law of regression|benevolence/, name => (/green|warmth/.test(name) ? 'm_heal_green' : 'm_heal')],
    [/pyromancy|fire|flame|combust|chaos|burn|magma|giantsflame|immolat|acid surge|boil|lava|catch|frenzied/, 'm_fire'], [/dark|hex|black|abyss|death|resonant|affinity|gnaw|ghost|rancorcall|swarm|bug|poison|toxic|rot\b|scarlet|gravelord|bleed|blood/, 'm_orb_dark'],
    [/barrier|shield|protect|force|wrath|vow|ward|guard|fortif|seek|guidance|homeward|miracle|order|discus|erdtree|golden|holy|litany|radag|incant/, 'm_star_gold'], [/dragon|agheel|greyoll|ekzykes|smarag|placid|roar|breath|maw|claw/, 'm_orb_red'], [/frost|ice|snow|adula|freez|soul|crystal|magic|glint|comet|star|moon|carian/, 'm_star'],
  ];

  const PILLS: Rule[] = [[/heart|fire|warm|blood|bull|life/, 'm_pills'], [/gold|celestial|loong|soul|yellow|tiger/, 'm_pills_gold'], [/green|ginseng|neutral|poison/, 'm_pills_green'], [/black|dark|iron|evil/, 'm_pills_dark']];
  const DRINKS: Rule[] = [[/jade|green|pine|serpent/, 'm_jug_green'], [/white|dry|loong|lamb/, 'm_jug_white'], [/dew|essence|broth|sunset/, 'm_cup']];
  const GOURDS: Rule[] = [[/scarlet|fiery|red|fire/, 'm_gourd_red'], [/jade|qing|lotus|xiang/, 'm_gourd_jade'], [/plague|supreme|multi/, 'm_gourd_dark'], [/immortal|buddha|stained/, 'm_gourd_white']];

  // ── Everything else ──
  const GOODS: Rule[] = [
    // Words that would be taken for something else further down.
    [/tassel/, 'm_knot'], [/banner/, 'm_mantle'], [/necklace/, 'm_amulet'], [/pouch|sachet/, 'm_sack'], [/hairpin/, 'm_needle'], [/compass|sundial/, 'm_compass'], [/shoes/, 'm_boots'], [/shirt|trousers|outfit/, 'm_tunic'], [/fist\b/, 'm_knuckles'], [/crossbow/, 'm_crossbow'], [/snuff|bottle/, 'm_vial_green'],
    [/\bmask\b/, 'm_mask'], [/pigeon feed/, 'm_seeds'], [/amber\b/, 'm_gem_orange'], [/token\b/, 'm_medal'], [/paperweight/, 'm_effigy'], [/(medicine|ritual) (pot|cauldron)/, 'm_jar'], [/crafting kit/, 'm_chest'], [/excrement|\bdung\b/, 'm_stone_dark'], [/\bcarp\b|tadpole/, 'bass'], [/turtle tear/, 'm_tear_blue'], [/sweet ice/, 'm_crystal_blue'], [/thunder tail/, 'm_horn_dark'],
    [/blood\b(?!.*(moss|gem|dagger|grease|pot\b|gorge|stopper))/, 'm_potion_red'], [/jade (twins|brush)|jade hair/, 'm_pendant'],
    // What a character always keeps.
    [/ashen estus|cerulean tears/, 'm_estus_blue'], [/estus|flask of|sunny|healing vial/, 'm_estus'], [/darksign|dark sigil/, 'm_ring_black'],
    [/relic\b.*(shard|frag)/, 'm_gem_purple'], [/bell bearing/, 'm_bearing'], [/cookbook/, BOOK], [/crystal tear|bubbletear|hardtear|cracked tear|hidden tear/, name => TEAR(name.replace('crystal', ''))], [/great rune|rune arc|mending rune/, 'm_rune'], [/golden rune|\brune\b|runes/, 'm_soul_gold'],
    [/firebomb|fire ?bomb|bomb\b|grenade|molotov/, name => (/black|cluster|grenade/.test(name) ? 'm_bomb' : 'm_firebomb')], [/\bpot\b|\burn\b|spraymist|aromatic/, POT], [/throwing|kunai|dart|kukri|knives|bignail|sawtooth|fan daggers/, 'm_knives'],
    [/grease|resin|bundle|pine|rouge/, name => (/drawstring|bundle/.test(name) ? POWDER(name) : { m_powder_red: 'm_jar_brown' }[POWDER(name)] || VIAL(name))],
    [/soul|spirit remnant|ergo (?!fragment)|will\b/, name => (/demon soul|boss|lord|king|dragon|core of|demon of|giant|gwyn|sif|nito|quelaag|priscilla|gwyndolin|ornstein|smough|moonlight butterfly|great|old one|guardian/.test(name) ? 'm_soul_boss' : SOUL(name))], [/humanity|human dregs/, 'm_spirit'],
    [/ergo fragment|quartz/, 'm_crystal_blue'], [/ember\b|coal|kindling|charcoal|bonfire ascetic/, name => (/magic|crystal|deep|ghost|divine/.test(name) ? 'm_coal_blue' : 'm_coal')],
    // Upgrades.
    [/slab|ancient dragon smithing|pure .*stone|boss weapon upgrade/, name => (/gold|divine|somber|white|pure/.test(name) ? 'm_slab_gold' : 'm_slab')], [/titanite.*chunk|stone chunk|chunk/, CHUNK], [/twinkling|demon titanite|petrified/, 'm_crystal_purple'], [/titanite|large .*stone shard|stone shard|shard\b/, SHARD],
    [/somber smithing|somberstone/, 'm_shard_dark'], [/smithing stone/, 'm_chunk'], [/ghost glovewort/, 'm_flower_blue'], [/glovewort/, 'm_flower_white'], [/moss clump/, name => (/purple|bloom/.test(name) ? 'm_moss_purple' : 'm_moss')], [/bolus|boluses|pellet|pill\b|medicament|troche/, name => first(PILLS, name) || 'm_pills_white'],
    // Keys, papers and books.
    [/\bkey\b/, name => (/gold|sword|master|bridge/.test(name) ? 'key_brass' : /rust|old|dungeon|cell|iron/.test(name) ? 'key_iron' : 'key_steel')], [/map\b|chart|ruins message/, 'map'], [/tome|book|codex|bible|scripture|sutra/, BOOK], [/scroll|parchment|excerpt|registry|formula|manual|poems|warrant/, 'm_scroll'],
    [/note|letter|message|about |report|writ\b|page|record r|record page|record f|record k|databox|painting|photo|times|tale|carving|hint|orders?\b/, name => (/carving/.test(name) ? 'm_mask' : 'recipe')], [/record/, 'm_record'], [/painted|portrait/, 'recipe'],
    // Food and plants.
    [/seedling|seeds?\b|kernel|pit\b|corn|grain|spice/, 'm_seeds'], [/mushroom|fungus|lingzhi|toadstool/, name => (/purple|snake|toxic|red|poison/.test(name) ? 'm_mushroom' : 'm_mushroom_brown')], [/ginseng|root\b|licorice|gentian(?! seed)|herba|shoots/, name => (/root|licorice|fire/.test(name) ? 'm_root_red' : 'm_root')],
    [/lotus/, name => (/gold|white|snow/.test(name) ? 'm_lotus_white' : 'm_lotus')], [/firefly|centipede|beetle|insect|silkworm|worm|bug|scarab|cicada|dragonfly|octopus|excrement/, name => (/gold/.test(name) ? 'm_insect_gold' : 'm_insect')], [/butterfly|moth/, 'm_butterfly'],
    [/raisin|berry|rowa|goji|grape|date\b|coral/, name => (/blue|frozen|rimed/.test(name) ? 'm_berries_blue' : 'm_berries')], [/fruit|peach|pear\b|apple|pomegranate|coconut(?! wine)/, name => (/gold|pear|yellow/.test(name) ? 'm_fruit_yellow' : /red|fire|blood/.test(name) ? 'm_fruit_red' : 'm_fruit')],
    [/grass|vermifuge|swordgrass|goldweed/, name => (/gold|dark/.test(name) ? 'm_grass_gold' : 'm_grass')], [/leaf|branch|twig|vine\b|frond|laurel|congealeaf/, name => (/gold|altus|erd|amber/.test(name) ? 'm_leaf_gold' : 'm_leaf')], [/blossom|flower|bloom|lily|rose|violet|bud\b|orchid|chrysanth|sunflower|petal|balm\b(?!.*oil)|primes|lilies/, FLOWER], [/herb|weed/, 'm_leaf'], [/moss/, 'm_moss'],
    [/feather|pinion|plume|quill/, name => (/dark|black|storm/.test(name) ? 'm_feather_dark' : 'm_feather')], [/liver|meat|flesh|cured|jerky|fowl|\bneck\b|clot|ovary|\bfingers?\b|tongue|tendon|hand\b|organ/, name => (/white|fowl|pale|pickled|turtle/.test(name) ? 'm_meat_white' : 'm_meat')], [/egg\b|eggs/, 'egg_white'], [/crab|prawn|shell\b|snail|tadpole|carp\b/, 'm_shell'],
    [/skull|jaw/, 'm_skull'], [/bone|vertebra|spine|rib\b/, 'm_bone'], [/fang|tooth|tusk|stinger|deathsting/, 'm_fang'], [/claw|talon|spider leg/, 'm_claw'], [/horn\b|antler/, name => (/dark|dusk|iron|venom|sky/.test(name) ? 'm_horn_dark' : 'm_horn')], [/scale|slough|carapace|husk/, name => (/gold/.test(name) ? 'm_scale_gold' : /red|fire/.test(name) ? 'm_scale_red' : 'm_scale')], [/hide|leather|pelt|fur\b/, 'm_hide'], [/eye\b|eyes|eyeball/, 'm_eye'], [/\bhair\b|whisker|gut|string|yarn|thread|threads|silk/, name => (/red|blood|venom/.test(name) ? 'm_spool_red' : 'm_spool')],
    // Drinks and medicine.
    [/wine|brew|spirit$|sake|romance|dew$|inebriation|broth|balm$|nine skies|essence$|tonic|draught/, name => first(DRINKS, name) || 'm_jug'], [/gourd|hulu/, name => first(GOURDS, name) || 'm_gourd'],
    [/powder|dust|ash\b|grain|sand\b|incense|mist/, name => (/powder|sand|ash|dust|incense/.test(name) ? (/powder/.test(name) ? POWDER(name) : DUST(name)) : 'm_powder')], [/decoction|potion|perfume|spice|oil|solvent|slime|serum|water|blessing|elixir|remedy|catalyst|restorative|concoction|ooze|jelly|everflow|acid|buff|cancel|vessel/, name => (/holy|divine|blessing|sacred/.test(name) ? 'm_potion_yellow' : POTION(name))],
    // Metal, wood and machines.
    [/copper|bronze ingot/, 'm_ingots_copper'], [/piece of gold|gold ingot|fine gold/, 'm_ingots_gold'], [/metal|iron|steel|ebongold|alloy|blacksteel|ingot|shotput/, name => (/dark|iron|ebon|black/.test(name) ? 'm_ingots_dark' : 'm_ingots')], [/timber|wood\b|wooden(?! (comb|toy))|bamboo/, 'm_timber'], [/gear\b|gears|crank|grinder|mechanical|spring|pump|parts?\b|tool kit|device|chainsaw|unit\b/, 'm_gears'], [/battery|pulse cell|core\b|cell\b|electronic/, name => (/fire|heart/.test(name) ? 'm_part_red' : 'm_part_blue')], [/cube|black box/, 'm_cube'],
    [/coin fruit|golden ?fruit/, 'm_fruit_yellow'], [/coin|token|penny/, name => (/rust|copper/.test(name) ? 'm_coin_rust' : /silver/.test(name) ? 'm_coin_silver' : 'm_coin')], [/medal|emblem|badge|insignia|crest|certificate|proof|favor/, 'm_medal'],
    // Things.
    [/lantern|lamp/, 'lantern'], [/\bwatch\b|clock|hourglass/, 'pocket_watch'], [/candle/, 'm_candle'], [/bell|chime|rattle/, 'm_bell_hand'], [/drum/, 'm_drum'], [/mirror/, 'm_mirror'], [/telescope|binocular|scope|spectacles/, 'm_lens'], [/compass|astrolabe/, 'm_compass'], [/needle|hairpin|\bcomb\b/, 'm_needle'], [/effigy|doll|puppet|statue|figure|idol|totem|buddha|monkey king/, 'm_effigy'], [/orb\b|sphere/, name => ({ red: 'm_orb_red', blue: 'm_orb_blue', purple: 'm_orb_dark' }[colour(name, ['red', 'blue', 'purple'], '')] || 'm_orb_white')],
    [/burr/, name => `m_gem_${/blue/.test(name) ? 'blue' : /orange/.test(name) ? 'orange' : 'yellow'}`], [/lacerating/, 'm_knives'], [/kiln|basin/, 'm_jar'], [/torch/, 'm_torch'], [/cinders|remains/, 'm_ash_urn'], [/syrup|stew/, 'm_cup'], [/maggot|cricket|pyrefly|scorpion/, 'm_insect'], [/mold/, 'm_moss_purple'], [/visage|head\b|brainpan/, 'm_mask'], [/iris/, 'm_flower_purple'],
    [/mask/, 'm_mask'], [/crown|headband/, 'm_crown'], [/ring\b|rings/, RING], [/seal\b/, 'm_ring_seal'], [/shackle|chain|collar|cuffs/, 'm_shackle'], [/necklace|pendant|locket/, 'm_amulet'], [/talisman|charm|ward\b|mandate|sigil/, 'm_paper_talisman'], [/bead|prayer/, 'm_beads'], [/jar\b|cauldron|vase/, 'm_jar'], [/box|casket|chest|cache/, 'm_chest'], [/sword|blade|dagger|spearhead/, SWORD], [/pearl/, PEARL],
    [/gem|jewel|crystal|agate|amethyst|quartz|cosmo|heart/, GEM], [/stone|ore\b|rock|gravel|relic|glintstone|fossil|glowstone/, name => (/gravity|dark|black|night/.test(name) ? 'm_stone_dark' : /red|blue|gold|green|fire|flame|crystal|rainbow|prism|magic|glint|star/.test(name) ? CHUNK(name) : 'm_stone')], [/cloth|ribbon|scarf|robe|cotton|blanket|shirt|outfit|cloak|banner|sash|silk/, 'm_cloth'], [/pouch|bag\b|sack/, 'm_sack'], [/letter|paper/, 'recipe'], [/fire|flame|blaz/, 'm_fire'], [/memory|dream|remembrance/, 'm_spirit_gold'],
  ];

  // The curios of Black Myth: Wukong and the talismans that have a shape of their own.
  const JEWELS: Rule[] = [
    [/tea bowl|bowl/, 'm_cup'], [/lantern|censer|lamp/, 'lantern'], [/beads|bead\b/, name => (/jade|cat/.test(name) ? 'm_beads_jade' : 'm_beads')], [/jar|reliquary|basket|pot\b/, 'm_jar'], [/chime|bell/, 'm_bell'], [/thunderstone|birthstone|stone$|fragment of/, 'm_stone'], [/twig|bamboo|branch|seed/, 'm_leaf'], [/brush|scratcher/, 'm_feather'], [/carp/, 'bass'], [/shell/, 'm_shell'],
    [/orb|crow|sphere/, PEARL], [/belt|hook|girdle/, 'm_bangle'], [/tablet|tally|registry|engraving/, 'm_slab_gold'], [/buddha|rabbit/, 'm_effigy'], [/hairpin|pin\b/, 'm_needle'], [/seal|button/, 'm_ring_seal'], [/spike|plate/, 'm_medal'], [/spine/, 'm_bone'], [/chain/, 'm_shackle'],
    [/mask|face/, 'm_mask'], [/ring\b/, RING], [/headscarf|wrap|veil|silk/, 'm_cloth'], [/gourd|pot|case|pouch|jar/, 'm_gourd'], [/fan\b/, 'm_fan'], [/cube|cage|device|puppet/, 'm_cube'], [/heart|core/, 'm_gem_red'], [/lantern/, 'lantern'], [/talisman|writ|token|order/, 'm_paper_talisman'], [/lionball|lion|firebal/, 'm_mask_beast'], [/whisk|plume|feather/, 'm_feather'], [/pendant|jade|knot/, 'm_pendant'], [/bracer|guard|gauntlet/, 'm_bracer'], [/scabbard|blade|dagger|sword|resolve/, 'm_dagger'], [/thread|string/, 'm_spool'], [/box|basin/, 'm_chest'], [/idol/, 'm_effigy'], [/mirror/, 'm_mirror'], [/icicle/, 'm_crystal_blue'], [/horn/, 'm_horn'], [/medallion|charm|scale|soreseal|scarseal|heirloom|favor|exultation|locket|crest|insignia|icon/, TALISMAN],
  ];

  const LEGION: Rule[] = [[/flamberge|fire/, 'm_part_red'], [/fulminis|elec/, 'm_part_blue'], [/aegis/, 'm_shield_great'], [/puppet string/, 'm_spool'], [/falcon|pile|pandemonium/, 'm_cannon']];
  const PARTS: Rule[] = [[/^frame/, 'm_part_frame'], [/^converter/, 'm_part_blue'], [/^cartridge/, 'm_part_red'], [/^liner/, 'm_part_gold']];
  const SPIRITS: Rule[] = [[/puppet|clay|jar/, 'm_effigy']];

  const first = (rules: Rule[], name: string) => {
    const found = rules.find(([words]) => words.test(name))?.[1];
    return typeof found === 'function' ? found(name) : found || '';
  };

  // ── What only a Resident Evil has ──
  const MODERN: Rule[] = [
    [/high-capacity mag|extended magazine|dual magazine|drum magazine|speed loader|magazine catch|increased capacity|shell holder/, 'm_mag'], [/suppressor|moderator|flash guard|compensator|muzzle brake|choke/, 'm_suppressor'], [/barrel|tube extension|nozzle/, 'm_barrel'], [/grip|cheek rest|foregrip/, 'm_grip'], [/trigger|action bar|duralumin bolt|reinforced bolt|titanium bolt/, 'm_trigger'], [/reinforced frame|regulator|condenser|spring/, 'm_gears'], [/fortified blade|blade durability|weapon durability/, 'knife_combat'],
    [/grenade launcher|gm 79|mgl/, 'm_launcher'], [/minigun/, 'm_minigun'], [/flamethrower|burner$|hot dogger|disposal tank/, 'm_flamer'], [/rai-den|spark shot|answerer|blaster/, 'm_railgun'], [/golden crowbar/, 'm_crowbar_gold'], [/crowbar/, 'm_crowbar'], [/fire poker/, 'm_poker'], [/kotetsu/, 'm_katana'], [/hellblaze/, 'm_sword_fire'], [/chainsaw|circular saw/, 'm_saw'], [/rocket pistol/, 'handcannon'], [/model shotgun|broken shotgun/, 'w870'], [/broken handgun/, 'sg09r'], [/remote bomb|detonator|emf/, 'm_remote'],
    [/acid rounds|corrosive/, 'm_rounds_green'], [/flame rounds/, 'm_rounds_red'], [/neuro rounds|needle cartridges/, 'm_rounds_blue'], [/rounds|rocket pistol ammo/, 'm_rounds'], [/blue herb/, 'm_leaf'], [/mixed herb/, 'herb_ggg'], [/infinite ammo/, 'ammo_handgun'],
    [/injector|vaccine|serum|necrotoxin|stabilizer|steroids|herbicide|dispersal/, 'm_syringe'], [/psychostimulants|supplements|pills|agent/, 'm_med_bottle'], [/strong chem/, 'm_potion_yellow'], [/chem fluid|acid|culture|solution/, 'm_potion_green'], [/test tube|tissue sample/, 'm_vial_green'], [/flask/, 'm_jar'], [/ink ribbon/, 'm_spool_red'],
    [/cassette|videotape|\btape|footage|\bmia$|happy birthday/, 'm_cassette'], [/fuse/, 'm_fuse'], [/battery|power cable/, 'm_battery'], [/chip|flash drive|gadget|electronic|electrical|modulator|plug/, 'm_chip'], [/cutters|tweezers|cutting tool/, 'm_cutters'], [/screwdriver|lock ?pick|corkscrew|tool\b/, 'm_screwdriver'], [/scissors/, 'm_scissors'], [/lighter/, 'm_lighter'], [/fire hose|rope/, 'm_rope'], [/switch handle|repair kit/, 'm_gears'],
    [/relief|slab|plate|block/, 'm_relief'], [/portable safe|baggage|\bcase$|tin$/, 'm_chest'], [/trophy/, 'chalice'], [/medallion|badge|crest/, 'm_medal'], [/license|email|tape player/, 'recipe'], [/toy axe|hatchet|heisenberg's hammer|crystal axe/, 'm_axe'], [/crystal (hammer|mace)/, 'm_mace'], [/teddy/, 'm_teddy'], [/doll|statuette|statue|angel|madalina|angie|puppet|leg$|d-series|animal \(|wooden goat|h.r..?svelgr/, 'm_effigy'],
    [/skull/, 'm_skull'], [/glasses/, 'm_lens'], [/crystal|glass/, 'm_crystal_blue'], [/dog's head|dog head/, 'm_mask_beast'], [/mold/, 'm_ingots'], [/jacket|clothes/, 'm_tunic'], [/hand$|juicy game|poultry|quality meat|chicken/, 'm_meat'], [/balloon/, 'm_pearl_red'],
    [/\d card|-up\b|go for \d|card\b|exchange|destroy|desire|escape|curse|conjure|desperation|happiness|love your enemy|dead silence|black magic|shield\+?$|mind shift|twenty-one/, 'm_cards'], [/cheese(?!cake)/, 'm_cheese'], [/cake/, 'm_cake'], [/beer/, 'm_beer'], [/cru\b|wine|virginis/, 'm_jug'], [/stew|tom yum|sugar|spice|baker family|garbage/, 'm_cup'], [/fork|spoon/, 'm_needle'], [/^knife/, 'knife_kitchen'], [/^axe$/, 'm_axe'], [/turret/, 'm_minigun'], [/chris's knife/, 'knife_combat'], [/albert (w\.|ramrod)/, 'sg09r'], [/thor's hammer/, 'w870'], [/ draw|trump|oblivion|perfect|clairvoyance|harvest|return|remove|shield assault/, 'm_cards'],
    [/upgrade|time bonus|defense i|speed up|impact i|toughness|guard up|quick reload|masochist|vengeance|brawler|adrenaline|health regen|ada wong/, 'm_medal'], [/transfusion/, 'm_potion_red'], [/flashlight/, 'm_torch'], [/track|receiver|relay|distributor/, 'm_chip'], [/pencil/, 'm_feather'], [/jack\b/, 'm_cutters'], [/lungs/, 'm_meat'], [/double helix/, 'm_crystal_blue'], [/filter|component/, 'm_gears'],
  ];

  // ── What only GTA VI has ──
  const GUNS: Record<string, string> = {
    pistol: 'm_pistol', revolver: 'm_revolver', smg: 'm_smg', shotgun: 'm_shotgun', assault_rifle: 'm_rifle', tactical_rifle: 'm_rifle_tan', sniper_rifle: 'm_sniper', small_game_rifle: 'm_sniper', machine_gun: 'm_machinegun', launcher: 'm_launcher', thrown: 'm_grenade',
  };
  const MELEE: Rule[] = [
    [/machete|katana|sword/, 'm_curved'], [/knife|cutter|cleaver|shank/, name => (/combat|soldier|hunting|bushcraft/.test(name) ? 'knife_combat' : /kitchen|fillet|chef|cleaver/.test(name) ? 'knife_kitchen' : /tactical|edc/.test(name) ? 'knife_tactical' : 'knife')], [/golf/, 'm_golf'], [/bat\b|cue|paddle|plank/, 'm_bat'], [/baton|nightstick|flashlight|cane/, 'm_baton'],
    [/sledge|hammer/, 'm_hammer'], [/axe|hatchet/, 'm_axe'], [/wrench/, 'wrench'], [/crowbar|jimmy/, 'm_crowbar'], [/pipe|poker|iron/, 'm_poker'], [/knuckle/, 'm_knuckles'], [/bottle/, 'm_beer'], [/rod\b/, 'm_staff_wood'], [/./, 'm_baton'],
  ];
  const THROWN: Rule[] = [[/sticky|c4|mine/, 'm_sticky'], [/molotov/, 'm_firebomb'], [/flash|smoke|tear/, 'grenade_flash'], [/rpg|h-at|rocket/, 'm_rocket'], [/dynamite/, 'dynamite'], [/./, 'm_grenade']];
  const FITTED: Rule[] = [
    [/suppressor|muzzle|brake|compensator|flash hider|choke/, 'm_suppressor'], [/scope|sight|optic|\bdot\b|magnif|reflex|holo/, 'scope'], [/round|magazine|\bmag\b|drum|clip|shell/, 'm_mag'], [/stock|grip|polymer|wood|rubber|wrap|leather|pearl/, 'm_grip'], [/barrel|short|long|heavy|"/, 'm_barrel'], [/trigger|competition/, 'm_trigger'],
    [/light|laser|torch/, 'laser'], [/camo|paint|gold|chrome|steel|finish|plating|color|colour|black|pink|dusk|dawn/, 'm_spray'], [/charm|sticker/, 'm_medal'],
  ];
  const WORN: Record<string, Rule[]> = {
    tops: [[/bikini|bra\b|bralette/, 'm_swimwear'], [/jacket|coat|hoodie|blazer|sweater|cardigan|windbreaker|puffer|sweatshirt|vest/, name => (/red|orange|pink|burgundy/.test(name) ? 'm_jacket_red' : 'm_jacket')], [/dress|gown|robe/, 'm_robe_red'], [/./, name => (/pink|red|purple|magenta|coral|orange/.test(name) ? 'm_tee_pink' : /white|gr[ae]y|cream|beige|ivory|silver/.test(name) ? 'm_tee_white' : 'm_tee')]],
    bottoms: [[/swim|bikini/, 'm_swimwear'], [/skirt/, 'm_skirt'], [/./, 'm_jeans']], shoes: [[/boot|heel/, 'm_boots'], [/./, name => (/blue|white|navy|green|aqua|teal/.test(name) ? 'm_sneaker_blue' : 'm_sneaker')]],
    hats: [[/mask|balaclava|bandana|face/, 'm_mask_gold'], [/helmet/, 'm_helm'], [/straw|sun|cowboy|bucket|fedora|boater/, 'm_hat'], [/./, name => (/blue|navy|white|gr[ae]y|green/.test(name) ? 'm_cap_blue' : 'm_cap')]],
    glasses: [[/./, 'm_shades']], underwear: [[/./, 'm_swimwear']], bags: [[/glove/, 'm_glove'], [/./, 'm_bag_hand']], phone: [[/./, 'm_phone']], piercings: [[/./, name => (/gold/.test(name) ? 'm_ring_gold' : 'm_ring_white')]],
    jewellery: [[/watch/, 'm_wristwatch'], [/necklace|chain|pendant|choker/, 'm_amulet'], [/bracelet|bangle|cuff/, 'm_bangle'], [/ring/, 'm_ring_gold'], [/./, 'm_wristwatch']], other: [[/helmet/, 'm_helm'], [/glove/, 'm_glove'], [/watch/, 'm_wristwatch'], [/mask/, 'm_mask_gold'], [/./, 'm_cloth']],
    cosmetics: [[/./, 'm_lipstick']], hair: [[/./, 'm_scissors']],
  };
  const POCKETS: Record<string, string> = { adrenaline: 'm_syringe', zombix: 'm_med_bottle', cigarettes: 'm_cigarettes', cigar: 'm_cigar', vape: 'm_vape', joint: 'm_joint', manifestick: 'm_crystal_purple', manifestick_pure: 'm_crystal_blue', coke: 'm_powder', trauma_kit: 'm_medkit', first_aid: 'first_aid_spray' };
  function cityOf(item) {
    const [category, name, kind] = [item.category, String(item.name || '').toLowerCase(), item.kind];
    if (category === 'Weapons' || category === 'Weapon finishes') {
      if (kind === 'melee' || (!kind && /knife|club|bat\b|baton|hammer/.test(`${name} ${item.note || ''}`.toLowerCase()))) return first(MELEE, `${name} ${category === 'Weapons' ? '' : item.note || ''}`.toLowerCase());
      if (kind === 'thrown' || /grenade|bomb|molotov/.test(name)) return first(THROWN, name);
      return /h-at|rpg/.test(name) ? 'm_rocket' : GUNS[kind] || 'm_pistol';
    }
    if (category === 'Weapon camos') return tinted('m_spray', { red: '', blue: '_blue', green: '_green', yellow: '_gold', purple: '_purple', white: '_white' }, ['', '_blue', '_green', '_gold', '_purple'][name.length % 5])(name);
    if (category === 'Weapon parts') return first(FITTED, name) || GUNS[kind] || 'm_gears';
    if (category === 'Ammo') return /rpg/.test(name) ? 'm_rocket' : /grenade/.test(name) ? 'm_grenade' : /sticky/.test(name) ? 'm_sticky' : /flash/.test(name) ? 'grenade_flash' : /flare/.test(name) ? 'm_rounds_red' : /shotgun/.test(name) ? 'm_ammo_red' : /stun|shocker|coil/.test(name) ? 'm_battery' : /spear/.test(name) ? 'm_bolt' : 'm_ammo';
    if (category === 'Consumables') return POCKETS[kind] || (/kit/.test(name) ? 'm_medkit' : /bar|snack/.test(name) ? 'm_bar' : /aid/.test(name) ? 'm_medkit' : 'm_pills_white');
    return first(WORN[kind] || WORN.other, name);
  }

  // ── What only a God of War has ──
  const NORSE: Rule[] = [
    [/blood mead/, 'm_mead'], [/i[ðd]unn|apple|fruit/, 'm_apple'], [/hacksilver/, 'm_coin_silver'], [/chaos (flame|spark)|chaos crest|primordial/, 'm_fire'], [/frozen (flame|spark)|glacial|eternal frost|chilling/, 'm_crystal_blue'], [/gale (flame|spark)/, 'm_crystal_green'], [/blades attunement|blade/, 'm_chaos_blade'], [/leviathan|axe\b/, 'm_leviathan'], [/draupnir|spear/, 'm_draupnir'],
    [/dew of (strength|health|vitality)/, 'm_tear_red'], [/dew of (cooldown|luck)/, 'm_tear_gold'], [/dew of defen/, 'm_tear_green'], [/dew of runic/, 'm_tear_blue'], [/dew/, 'm_tear_purple'], [/resurrect/, 'm_runestone_green'], [/entry stone|rage stone|slumbering/, 'm_runestone_red'], [/hilt/, 'm_handle'], [/key\b/, 'key_brass'], [/tooth/, 'm_fang'], [/claw/, 'm_claw'], [/tear\b|tears\b/, 'm_tear_blue'],
    [/skull/, 'm_skull'], [/helm|helmet/, 'm_helm'], [/hand\b/, 'm_glove'], [/bone/, 'm_bone'], [/scraps|rawhide|leather/, 'm_hide'], [/scale/, 'm_scale'], [/ember|coals|slag|ashes|crest/, 'm_ember'], [/dust|mist|haze/, 'm_dust'], [/remnant|rubble|fossil|heart/, 'm_stone_dark'], [/ingot|steel|iron|metal|alloy|gold\b/, name => (/gold/.test(name) ? 'm_ingots_gold' : 'm_ingots')],
    [/crystal|shard|fragment/, 'm_crystal_purple'], [/ring\b/, 'm_ring_gold'], [/coin|token/, 'm_coin_old'], [/seal/, 'm_ring_seal'], [/whetstone|ore\b|stone/, 'm_stone'], [/timber|stonewood|root/, 'm_timber'], [/cup/, 'm_cup'], [/meal/, 'm_meat'], [/horn/, 'm_horn'], [/seed/, 'm_seeds'], [/scroll|journal|poems|lore|tablet|map/, 'm_scroll'], [/hammer/, 'm_hammer'], [/trap|broken belt|bracers|cuirass/, 'm_bracer'], [/thread/, 'm_spool'], [/health|vital/, 'm_orbs_green'], [/rage|fury/, 'm_orbs_red'], [/unlock|cipher|flag|reward|upgrade|triumph|chosen/, 'm_medal'], [/leaves|leaf/, 'm_leaf_gold'], [/jewel|heirloom|gem/, 'm_gem_green'], [/essence|breath|scream|echo|crackle/, 'm_soul_blue'], [/eye/, 'm_eye'], [/glaive|gambanteinn/, 'm_glaive'], [/breaker/, 'm_hammer'], [/brand|mark/, 'm_medal'], [/cinder|sacrifice/, 'm_ember'], [/talisman/, 'm_talisman'], [/xp\b/, 'm_star_gold'], [/rune/, 'm_rune'], [/trophy/, 'm_medal'], [/pouch|offerings/, 'm_sack'], [/orb|echo/, 'm_orbs_blue'], [/artifact|trib|left behind/, 'm_chest'],
  ];
  function norseOf(item) {
    const [category, name] = [String(item.category || ''), String(item.name || '').toLowerCase()];
    const shade = (start, standard) => start + (/fire|burn|muspel|blaz|magma|flame|strength|chaos|rage|fury|hades/.test(name) ? 'red' : /frost|ice|nifl|runic|magic|cooldown|mist/.test(name) ? 'blue' : /health|vital|heal|surviv|life/.test(name) ? 'green' : /luck|gold|xp|hacksilver/.test(name) ? 'gold' : standard);
    if (/chest armour|^armour|valhalla armour/i.test(category)) return /rond/.test(name) ? 'm_shield_small' : /leather|hide|wrap|traveler|hunter|bear/.test(name) ? 'm_tunic' : /royal|gold|zeus|sól|radiance|gullin|dwarven|majestic/.test(name) ? 'm_lamellar_gold' : /steel|breastplate|berserker|ares|dragon|scale/.test(name) ? 'm_plate' : 'm_lamellar';
    if (/wrist/i.test(category)) return /gauntlet|gauntle|fist/.test(name) ? 'm_gauntlet' : 'm_bracer';
    if (/waist/i.test(category)) return 'm_skirt';
    if (/runes/i.test(category)) return shade('m_enchant_', ['purple', 'white', 'gold', 'blue'][[...String(item.ref || name)].reduce((sum, letter) => sum + letter.charCodeAt(0), 0) % 4]);
    if (/enchant/i.test(category)) return shade('m_enchant_', 'purple');
    if (/runic attack/i.test(category)) return shade('m_runestone_', /chaos|blade|hyperion|spartan|furies|titans|nemean|prometheus|apollo|artemis|icarus|tartarus/.test(name) ? 'red' : 'blue');
    if (/axe pommel/i.test(category)) return 'm_pommel_axe';
    if (/blades pommel/i.test(category)) return 'm_pommel_blades';
    if (/shield/i.test(category)) return 'm_guardian';
    if (/atreus/i.test(category)) return /bow/.test(name) ? 'm_bow' : /arrow|quiver/.test(name) ? 'm_arrow_light' : /tunic|vestment|guard/.test(name) ? 'm_tunic' : 'm_dagger';
    if (/skills/i.test(category)) return /rage/.test(name) ? 'm_fire' : /blade/.test(name) ? 'm_chaos_blade' : /axe/.test(name) ? 'm_leviathan' : 'm_gesture';
    if (/talisman/i.test(category)) return /stone/.test(name) ? 'm_runestone_blue' : /horn/.test(name) ? 'm_horn' : /amulet/.test(name) ? 'm_amulet' : shade('m_talisman_', 'blue').replace('_gold', '');
    if (/lore/i.test(category)) return /brooch/.test(name) ? 'm_medal' : 'm_scroll';
    return first(NORSE, name) || (/key/i.test(category) ? 'm_chest' : 'm_sack');
  }

  // ── What only Sekiro has ──
  const ASHINA: Rule[] = [
    [/firecracker|spark\b/, 'm_firecracker'], [/shuriken|kunai|gouging/, 'm_shuriken'], [/sen throw/, 'm_coin'], [/flame vent|sacred flame|leaping flame/, 'm_flamer'], [/\baxe/, 'm_axe'], [/mist raven/, 'm_feather_dark'], [/sabimaru/, 'm_dagger_curved'], [/umbrella/, 'm_umbrella'], [/abduction|vortex/, 'm_fan_leaf'], [/spear/, 'm_spear'], [/whistle|echo|malcontent/, 'm_whistle'],
    [/^memory|^remnant|another's memory/, name => (/remnant/.test(name) ? 'm_memory_blue' : 'm_memory')], [/prayer bead/, 'm_prayer_bead'], [/prayer necklace/, 'm_beads'], [/spirit emblem|confetti|promissory/, 'm_paper_emblem'], [/healing gourd|green mossy/, 'm_gourd_jade'], [/withered red/, 'm_gourd_red'], [/purple gourd/, 'm_gourd_dark'], [/gourd seed/, 'm_seeds'], [/pellet|sugar|spiritfall/, name => (/ako/.test(name) ? 'm_pills' : /ungo/.test(name) ? 'm_pills_green' : /gokan|yasha/.test(name) ? 'm_pills_gold' : /gachiin/.test(name) ? 'm_pills_dark' : 'm_pills_white')],
    [/red lump/, 'm_gem_red'], [/rice/, 'm_cup'], [/persimmon/, 'm_fruit_red'], [/fine snow|powder|mercury/, name => (/yellow/.test(name) ? 'm_dust_gold' : /black/.test(name) ? 'gunpowder' : 'm_powder')], [/liver|viscera/, 'm_meat'], [/bite down|tooth/, 'm_fang'], [/medicine|agent/, 'm_powder_green'], [/balloon/, 'm_pearl_red'], [/purse/, 'm_coin'], [/jizo|idol/, 'm_effigy'], [/bell/, 'm_bell'], [/tanto|kusabimaru|mortal blade/, 'm_katana'], [/monocular/, 'monocle'], [/shard/, 'm_chunk'], [/ash\b/, 'm_dust'], [/oil/, 'm_jar'], [/snap seed/, 'm_seeds'], [/grass/, 'm_grass_gold'], [/tally/, 'm_slab_gold'], [/scroll/, 'm_scroll'], [/blood/, 'm_vial'],
    [/droplet|tears/, name => (/sakura/.test(name) ? 'm_tear_purple' : 'm_tear_red')], [/scrap (iron|magnetite)|adamantite/, 'm_ingots_dark'], [/wax/, 'm_candle'], [/lapis/, 'm_gem_blue'], [/prosthetic$/, 'm_prosthetic'], [/text|letter|note\b|diary|chapter|scrap|catalogue|description|sutra|memo/, 'm_scroll'], [/lotus/, 'm_lotus'], [/flower|branch/, 'm_flower_white'], [/shelter stone/, 'm_stone'], [/mask/, 'm_mask'], [/charm/, 'm_amulet'], [/carp|bait|whisker/, 'm_scale_red'], [/pinwheel/, 'm_flower_red'], [/sake|booze/, 'm_jug'], [/water/, 'm_urn_blue'], [/key/, 'key_brass'], [/finger/, 'm_bone'],
  ];
  function ashinaOf(item) {
    const [category, name] = [String(item.category || ''), String(item.name || '').toLowerCase()];
    if (/combat arts/i.test(category)) return /kick|strike|prayer|praying|monk/.test(name) ? 'm_gesture' : /mortal/.test(name) ? 'm_sword_fire' : /shadow/.test(name) ? 'm_dagger' : 'm_katana';
    if (/ninjutsu/i.test(category)) return 'm_paper_talisman';
    if (/attire/i.test(category)) return 'm_robe';
    if (/skills/i.test(category)) return /medicine/.test(name) ? 'm_gourd_jade' : /karma/.test(name) ? 'm_beads' : /breath/.test(name) ? 'm_lotus_white' : /prosthetic|hook/.test(name) ? 'm_prosthetic' : /carp|water/.test(name) ? 'm_scroll' : 'm_gesture';
    return first(ASHINA, name) || (/key/i.test(category) ? 'm_chest' : 'm_sack');
  }

  // ── What only GTA: The Trilogy has ──
  const TRILOGY: Rule[] = [
    [/knuckles/, 'm_knuckles'], [/screwdriver/, 'm_screwdriver'], [/golf/, 'm_golf'], [/pool cue|cane|dildo|vibrator/, 'm_baton'], [/nightstick/, 'm_baton'], [/baseball/, 'm_bat'], [/cleaver|machete/, 'm_curved'], [/katana/, 'm_katana'], [/chainsaw/, 'm_saw'], [/knife/, 'm_dagger'], [/hammer|shovel/, 'm_hammer'],
    [/remote|satchel|detonator/, 'm_remote'], [/tear gas/, 'm_grenade'], [/molotov/, 'm_firebomb'], [/grenade/, 'grenade_hand'], [/rocket|rpg/, 'rocket_launcher'], [/flame/, 'm_flamer'], [/minigun/, 'm_minigun'], [/m60/, 'm_machinegun'], [/python|eagle/, 'm_revolver'], [/pistol|9mm/, 'm_pistol'],
    [/sawn/, 'sawed_off'], [/spas|combat/, 'riot_gun'], [/shotgun/, 'm_shotgun'], [/tec|uzi|smg|ingram|mp5/, 'm_smg'], [/sniper|psg/, 'm_sniper'], [/country/, 'm1903'], [/ak-47|m4|ruger/, 'm_rifle'], [/camera/, 'camera'], [/spray/, 'm_spray_green'], [/extinguisher/, 'm_spray'], [/flowers/, 'm_flower_red'], [/goggles/, 'm_shades'], [/parachute/, 'm_sack'],
  ];

  // ── What only GTA V has: the name first, then the kind of weapon ──
  const LOS_SANTOS: Rule[] = [
    [/^knife/, 'knife_combat'], [/nightstick/, 'm_baton'], [/hammer/, 'm_hammer'], [/bat$/, 'm_bat'], [/crowbar/, 'm_crowbar'], [/golf/, 'm_golf'], [/bottle/, 'm_beer'], [/dagger/, 'm_dagger'], [/knuckles/, 'm_knuckles'], [/machete/, 'm_curved'], [/hatchet/, 'm_axe'],
    [/stun gun/, 'm_battery'], [/revolver|marksman pistol/, 'm_revolver'], [/pistol \.50|heavy pistol/, 'handcannon'], [/vintage/, 'm1903'], [/gusenberg/, 'chicago'], [/machine pistol|micro/, 'tmp'], [/combat mg|^mg/, 'm_machinegun'], [/sawed/, 'sawed_off'], [/musket/, 'm1903'], [/assault shotgun|heavy shotgun/, 'striker'], [/pump/, 'w870'], [/special carbine|advanced/, 'm_rifle_tan'],
    [/grenade launcher/, 'm_launcher'], [/^rpg|homing/, 'rocket_launcher'], [/firework/, 'm_firecracker'], [/minigun/, 'm_minigun'], [/railgun/, 'm_railgun'], [/^grenade$/, 'grenade_hand'], [/sticky/, 'm_sticky'], [/gas$/, 'm_grenade'], [/molotov/, 'm_firebomb'], [/mine$/, 'mine'], [/jerry/, 'boat_fuel'], [/parachute/, 'm_sack'], [/^baseball$/, 'm_pearl'],
  ];
  const LOS_SANTOS_KINDS = { Melee: 'm_baton', Pistols: 'm_pistol', 'SMGs & MGs': 'm_smg', Rifles: 'm_rifle', Shotguns: 'm_shotgun', 'Sniper Rifles': 'm_sniper', Heavy: 'm_launcher', Thrown: 'm_grenade' };

  // ── What only Devil May Cry has ──
  const DEMONS: Rule[] = [
    [/handgun/, 'm_pistol'], [/shotgun/, 'm_shotgun'], [/needlegun/, 'm_needle'], [/grenadegun/, 'm_launcher'], [/nightmare/, 'm_cannon'], [/alastor/, 'm_sword_frost'], [/ifrit/, 'm_gauntlet'], [/sparda/, 'm_scythe'], [/yamato/, 'm_katana'], [/force edge/, 'm_sword'],
    [/vital star/, 'm_shard_green'], [/devil star/, 'm_shard_dark'], [/untouchable/, 'm_shard_gold'], [/holy water/, 'm_vial_blue'], [/bangle/, 'm_bangle'], [/luminite/, 'm_orb_white'], [/rusty key/, 'key_rust'], [/staff/, 'm_staff_wood'], [/amulet/, 'm_amulet'], [/shield/, 'm_shield'], [/death sentence|portrait/, 'm_book'], [/soul/, 'm_soul_blue'],
    [/trident/, 'm_trident'], [/guiding light/, 'lantern'], [/pride of lion/, 'head_lion'], [/^sign/, 'm_medal'], [/chalice/, 'chalice'], [/lances/, 'm_lance'], [/wheel/, 'halo_wheel'], [/egg/, 'egg_gold'], [/elixir/, 'm_potion_red'], [/quicksilver/, 'm_vial'], [/philosopher's stone/, 'm_gem_red'],
  ];

  // ── What only The Witcher 3 has ──
  const CONTINENT: Rule[] = [
    [/apple|pear\b|plum|berr(y|ies)|cherry$|grape|banana|lemon|fruit|olive/, name => (/banana|lemon|pear|golden/.test(name) ? 'm_fruit_yellow' : /blueberr/.test(name) ? 'm_berries_blue' : /berr|grape|cherry/.test(name) ? 'm_berries' : /apple/.test(name) ? 'm_apple' : 'm_fruit')],
    [/bread|bun\b|brioche|baguette|sandwich|cookies|dumpling|toffee|candy/, 'm_cake'], [/cheese|camembert/, 'm_cheese'], [/fish/, 'm_meat_white'], [/meat|pork|ham\b|mutton|chicken|canard|pate|rillettes/, 'm_meat'], [/egg/, 'egg_white'], [/water$/, 'm_vial_blue'], [/lager|stout|kriek|beer/, 'm_beer'], [/honey/, 'm_jar'],
    [/chardonnay|merlot|noir|shiraz|cabernet|valjean|rouge|blanc|erveluce|est est|white$/, 'm_jug'], [/spirit|vodka|cordial|herbal|rye|alcohest|gull|drink/, 'm_med_bottle'], [/pepper|onion|cucumber|potato/, 'm_root'],
    [/necklace/, 'necklace'], [/\bring\b/, name => (/emerald/.test(name) ? 'm_ring_green' : /ruby/.test(name) ? 'm_ring_red' : /sapphire/.test(name) ? 'm_ring_blue' : 'm_ring_iron')], [/dust|powder/, name => (/gold|amber/.test(name) ? 'm_dust_gold' : /sapphire|infused/.test(name) ? 'm_dust_blue' : 'm_dust')],
    [/ingot/, name => (/copper|orichalcum/.test(name) ? 'm_ingots_copper' : /gold/.test(name) ? 'm_ingots_gold' : /dark|meteor/.test(name) ? 'm_ingots_dark' : 'm_ingots')], [/ore$|mineral|meteorite|coal|sulfur|quebrith|calcium|saltpetre|wine stone/, name => (/gold/.test(name) ? 'm_chunk_gold' : /green|malachite/.test(name) ? 'm_chunk_green' : /coal/.test(name) ? 'm_coal' : 'm_chunk')],
    [/diamond/, 'm_gem_white'], [/emerald/, 'm_gem_green'], [/ruby/, 'm_gem_red'], [/amber/, 'm_gem_orange'], [/pearl/, 'm_pearl'], [/crystal/, 'm_crystal_blue'], [/shard/, 'm_shard_blue'],
    [/leather|hide|pelt|skin|fur\b/, 'm_hide'], [/linen|silk|cotton|cloth|vest|suit/, 'm_cloth'], [/thread|string|twine|rope|wire|fiber/, 'm_spool'], [/timber|haft|wood/, 'm_timber'], [/parchment|note|letter|book|journal|diary|necronomicon|contract|notice/, 'm_scroll'], [/feather/, 'm_feather'], [/scale|plate|carapace/, 'm_scale'],
    [/eyes?$/, 'm_eye'], [/tooth|teeth|fang|claw|talon|pincer|mandible/, 'm_fang'], [/bone/, 'm_bone'], [/heart|liver|brain|tongue|stomach|ear$|cords/, 'm_meat'], [/blood/, 'm_vial'], [/venom|saliva|extract|discharge/, 'm_vial_green'], [/essence|aether|albedo|rebis|nigredo|rubedo|vermilion|hydragenum|vitriol/, 'm_orb_blue'], [/hair/, 'm_rope'],
    [/moss|mold/, 'm_moss'], [/mushroom|puffball|cortinarius|sewant/, 'm_mushroom_brown'], [/lotus/, 'm_lotus'], [/petals|blossoms|flowers|verbena|arenaria|myrtle|celandine/, 'm_flower_white'], [/seeds/, 'm_seeds'], [/root/, 'm_root'], [/doll/, 'm_teddy'], [/jug|bottle/, 'm_jug_white'], [/spoon|ladle|cup|mug|teapot|platter|candelabra/, 'm_cup'], [/torch/, 'm_torch'], [/tools/, 'm_hammer'], [/lute/, 'm_pipa'], [/nails|whetstone/, 'm_stone'],
  ];
  function continentOf(item) {
    const [category, name] = [String(item.category || ''), String(item.name || '').toLowerCase()];
    if (/^weapons$/i.test(category)) return /mace|club/.test(name) ? 'm_mace' : /axe/.test(name) ? 'm_axe' : /silver|aerondight/.test(name) ? 'm_sword_frost' : 'm_sword';
    if (/^crossbows$/i.test(category)) return 'm_crossbow';
    if (/^armour$/i.test(category)) return /gloves|gauntlet/.test(name) ? 'm_gauntlet' : /boots|shoes/.test(name) ? 'm_boots' : /pants|trousers/.test(name) ? 'm_trousers' : /elegant|casual|suit/.test(name) ? 'm_jacket' : 'm_lamellar';
    if (/^horse/i.test(category)) return /bag/i.test(name) ? 'm_sack' : /blind/i.test(name) ? 'm_mask_beast' : 'm_hide';
    if (/^potions$/i.test(category)) return tinted('m_potion_', { red: 'red', blue: 'blue', green: 'green', yellow: 'yellow', purple: 'purple' }, ['red', 'blue', 'green', 'yellow', 'purple'][name.replace(/ \(.*/, '').length % 5])(name);
    if (/^oils$/i.test(category)) return ['m_vial', 'm_vial_blue', 'm_vial_green'][name.replace(/ \(.*/, '').length % 3];
    if (/^bombs$/i.test(category)) return /snow|frost/.test(name) ? 'm_orb_blue' : 'm_firebomb';
    if (/^decoctions$/i.test(category)) return 'm_potion_dark';
    if (/^bolts$/i.test(category)) return 'm_bolt';
    if (/^repair kits$/i.test(category)) return 'm_hammer';
    if (/^runes/i.test(category)) return /^glyph/.test(name) ? 'm_runestone_gold' : /greater/.test(name) ? 'm_runestone_red' : 'm_runestone_blue';
    if (/^mutagens$/i.test(category)) return /blue/.test(name) ? 'm_orbs_blue' : /green/.test(name) ? 'm_orbs_green' : /red/.test(name) ? 'm_orbs_red' : 'm_soul_green';
    if (/^dyes$/i.test(category)) return tinted('m_spray', { red: '', blue: '_blue', green: '_green', yellow: '_gold', purple: '_purple', white: '_white' }, '')(name);
    if (/^recipes|^letters/i.test(category)) return 'm_scroll';
    if (/^gwent/i.test(category)) return 'm_cards';
    if (/^trophies$/i.test(category)) return 'm_skull';
    if (/^quest/i.test(category)) return first(CONTINENT, name) || 'm_chest';
    return first(CONTINENT, name) || (/ingredients/i.test(category) ? 'm_leaf' : /food/i.test(category) ? 'm_jug' : 'm_sack');
  }

  // Function = Modern Of
  // A picture for what distrix11 did not draw, or nothing.
  function modernOf(item) {
    const name = String(item.name || '').toLowerCase();
    return first(MODERN, name) || first(GOODS, name) || (/key/i.test(item.category || '') ? 'm_chest' : /treasure/i.test(item.category || '') ? 'm_gem_yellow' : /part/i.test(item.category || '') ? 'm_gears' : 'm_sack');
  }

  // Function = Armour
  function armour(category, name, item) {
    const place = /head|hats?$/.test(category) ? 'head' : /bracers|arms/.test(category) ? 'arms' : /leg/.test(category) ? 'legs' : /^armour$/.test(category) ? 'body' : icons.iconOf(item);
    return ARMOUR_USUAL[place] ? first(ARMOUR[place], name) || ARMOUR_USUAL[place] : 'm_tunic';
  }

  // Wuchang, 7 Days to Die and Assassin's Creed (0.7.0): what is worn, held or
  // fired is read first, and each kind has its own picture when no word helps.
  const GEAR: Rule[] = [
    [/goggles|glasses/, 'm_shades'], [/mask|: head$/, 'm_mask'], [/crown|headdress/, 'm_crown'], [/hood|cowl/, 'm_hood'], [/helm|headband|headgear|bandana/, 'm_helm'], [/\bhat\b|fedora|tricorn/, 'm_hat'], [/\bcap\b/, 'm_cap'],
    [/vambrace|bracer|armguard|: arms$/, 'm_bracer'], [/gauntlet/, 'm_gauntlet'], [/glove/, 'm_glove'], [/sneaker/, 'm_sneaker'], [/boots|shoes|sandals|: feet$/, 'm_boots'], [/greaves|leg armor/, 'm_greaves'], [/jeans/, 'm_jeans'], [/pants|trousers|breeches|legging|: legs$/, 'm_trousers'],
    [/waist|skirt/, 'm_skirt'], [/cape|cloak|mantle|poncho/, 'm_mantle'], [/beads/, 'm_beads'], [/jacket|coat/, 'm_jacket'], [/t-?shirt/, 'm_tee'], [/robe/, 'm_robe'], [/shirt|tunic|dress|garment|attire|outfit|costume|set$|: torso$/, 'm_tunic'], [/chest|armou?r|brigandine|spaulder/, 'm_plate'],
  ];
  const HELD: Rule[] = [
    [/hidden blade/, 'm_dagger'], [/magnum/, 'm_revolver'], [/pistol/, 'm_pistol'], [/shotgun|blunderbuss/, 'm_shotgun'], [/sniper/, 'm_sniper'], [/mp5|smg/, 'm_smg'], [/rifle|ak-?47|musket/, 'm_rifle'], [/rocket launcher/, 'rocket'], [/crossbow/, 'm_crossbow'], [/\bbow\b/, 'm_bow'],
    [/pickaxe|tomahawk/, 'm_pommel_axe'], [/halberd|bardiche|naginata/, 'm_halberd'], [/greataxe|two.?handed axe|dane axe/, 'm_greataxe'], [/axe/, 'm_axe'], [/sledge|hammer/, 'm_hammer'], [/mace|war club/, 'm_mace'], [/club|\bbat\b/, 'm_club'], [/flail/, 'm_flail'], [/shield/, 'm_shield'],
    [/chainsaw/, 'm_saw'], [/wrench/, 'wrench'], [/auger|screwdriver/, 'm_screwdriver'], [/shovel|\bhoe\b/, 'm_staff_wood'], [/nailgun|repair/, 'm_part_frame'], [/scythe/, 'm_scythe'], [/sickle|kama/, 'm_sickle'], [/trident/, 'm_trident'], [/spear|lance/, 'm_spear'], [/whip/, 'm_whip'],
    [/katana|tachi/, 'm_katana'], [/cutlass|sabre|saber|falchion|scimitar|sica/, 'm_curved'], [/rapier|smallsword|estoc/, 'm_rapier'], [/dagger|knife|shiv|stiletto/, 'm_dagger'], [/staff/, 'm_staff_wood'],
  ];
  const MISCELLANY: Rule[] = [
    [/schematic|scheme|plan$/, 'recipe'], [/magazine|\bbook/, 'm_book'], [/shotgun shell/, 'm_rounds_red'], [/rocket/, 'm_rocket'], [/bullet|\bround/, 'm_ammo'], [/crossbow bolt/, 'm_bolt'], [/arrow/, 'm_arrow'], [/horseshoe/, 'm_shackle'], [/flag\b|sails?\b/, 'm_cloth_white'], [/wheel/, 'halo_wheel'], [/figurehead/, 'm_effigy'], [/\bhull/, 'm_timber'], [/shields/, 'm_shield'],
    [/^cape|cloak/, 'm_mantle'], [/^dye/, 'm_vial'], [/drachma|dirham|^mon$|money|florin|reales/, 'm_coin'], [/pouch|sack slot/, 'm_sack'], [/bandage|splint|first aid|health kit/, 'm_medkit'], [/painkiller|antibiotic|vitamin/, 'm_pills_white'], [/beer|moonshine/, 'm_beer'], [/water|juice|\btea\b|coffee/, 'm_jug'],
    [/honey|^can /, 'm_jar'], [/bread|pie\b|cake|blueberry p/, 'm_cake'], [/gas can/, 'boat_fuel'], [/flashlight/, 'm_torch'], [/femur|skeleton/, 'm_bone'], [/chisel/, 'm_needle'], [/^"/, 'm_scroll'], [/pistol grip/, 'm_grip'],
  ];
  const USUAL = {
    longswords: 'm_greatsword', axes: 'm_greataxe', 'dual blades': 'm_twinblade', 'one-handed swords': 'm_sword', spears: 'm_spear', weapons: 'm_sword', bows: 'm_bow', tools: 'm_hammer', 'weapon parts': 'm_part_frame', ammunition: 'm_ammo',
    'clothing and armour': 'm_tunic', armour: 'm_plate', outfits: 'm_tunic', 'outfits and looks': 'm_tunic', 'capes and colours': 'm_mantle', gear: 'm_lamellar', dyes: 'm_vial', 'food and drink': 'm_meat_white', medicine: 'm_med_bottle', books: 'm_book', quests: 'recipe', 'vehicle parts': 'm_gears', blocks: 'm_cube', resources: 'm_stone', materials: 'm_chunk',
    'treasure chests': 'm_chest', collectibles: 'm_coin_old', 'collectibles and quest items': 'm_coin_old', goods: 'm_barrel', 'trade goods': 'm_barrel', 'crafting plans': 'recipe', plans: 'recipe', upgrades: 'm_part_gold', 'weapon upgrades': 'm_part_blue', 'gang upgrades': 'm_part_gold', 'decorations and schemes': 'recipe', tattoos: 'm_paper_emblem', 'hair and beards': 'm_scissors',
    powers: 'm_star_gold', longship: 'm_timber', 'ship looks': 'm_timber', 'ship weapons and upgrades': 'm_cannon', mounts: 'm_shackle', 'mounts and eagles': 'm_shackle', ravens: 'm_feather_dark', pets: 'm_fang', trinkets: 'm_amulet', pendants: 'm_amulet', officers: 'm_hat', runes: 'm_rune', 'keys and quest items': 'recipe',
  };
  const ADVENTURE = /^(wuchang|seven-days-to-die|assassins-creed)/;
  function adventureOf(item) {
    const [category, name] = [String(item.category || '').toLowerCase(), String(item.name || '').toLowerCase()];
    if (/^(longswords|axes|dual blades|one-handed swords|spears|weapons|bows|tools|weapon parts)$/.test(category)) return first(HELD, name) || USUAL[category];
    if (/^(armour|clothing and armour|outfits|outfits and looks|capes and colours|pendants)$/.test(category)) return (category !== 'pendants' && first(GEAR, name)) || USUAL[category];
    if (/^(quests|blocks|tattoos|gear|upgrades|decorations and schemes|hair and beards|ravens|mounts|mounts and eagles|powers|officers|runes)$/.test(category)) return (category === 'runes' && !/great/.test(name) ? 'm_soul_gold' : first(category === 'upgrades' ? MISCELLANY : [], name)) || USUAL[category];
    const found = first(MISCELLANY, name) || modelOf(item);
    return found === 'm_sack' ? USUAL[category] || found : found;
  }

  // Hogwarts Legacy: potions, plants, what beasts give, and brooms.
  const WIZARD: Rule[] = [
    [/wiggenweld/, 'm_potion_green'], [/edurus/, 'm_potion_dark'], [/maxima/, 'm_potion_red'], [/focus potion/, 'm_potion_blue'], [/thunderbrew/, 'm_potion_purple'], [/invisibility/, 'm_potion_yellow'], [/felix/, 'm_vial'],
    [/cabbage/, 'm_moss'], [/mandrake/, 'm_root'], [/tentacula/, 'm_moss_purple'], [/feather/, 'm_feather'], [/unicorn hair|thestral hair|fur$/, 'm_hide'], [/graphorn/, 'm_horn'], [/toad wart/, 'm_dust_red'], [/moonstone/, 'm_crystal_blue'],
    [/eggs/, 'egg_white'], [/dittany|mallowsweet|knotgrass/, 'm_leaf'], [/fluxweed/, 'm_grass'], [/shrivelfig/, 'm_fruit'], [/toadstool/, 'm_mushroom'], [/juice/, 'm_vial_green'], [/lacewing/, 'm_insect'], [/tongue/, 'm_meat'], [/fang/, 'm_fang'],
    [/stench/, 'm_vial_blue'], [/bogeys/, 'm_dust_gold'], [/broom/, 'm_staff_wood'], [/^gloves/, 'm_glove'], [/^glasses/, 'm_shades'], [/^hat/, 'm_hat'], [/^scarf/, 'm_cloth'], [/^cloak/, 'm_mantle'], [/^outfit/, 'm_robe'],
  ];

  // Kingdom Come, Palworld, Monster Hunter, Onimusha, Xenoverse and Immortals
  // (0.7.1): the word of the name first, then the kind.
  const GEARED = /^(kingdom-come|palworld|monster-hunter|onimusha|xenoverse|immortals)/;
  const FINDS: Rule[] = [
    [/schematic|sketch|^recipe|recipe$|^map|\bmaps?\b|manual|instructions|exchange$/, 'recipe'], [/\bbook|codex|history$/, 'm_book'], [/letter|scroll|note\b|deed|message|contract/, 'm_scroll'],
    [/\bdice\b|\bdie\b/, 'm_cube'], [/badge|medal\b/, 'm_medal'], [/lockpick/, 'm_needle'], [/\bkit\b/, 'm_medkit'], [/bandage/, 'm_cloth_white'], [/whetstone|grindstone/, 'm_stone'], [/torch|lantern/, 'm_torch'],
    [/^sage$|chamomile|marigold|nettle|mint|wormwood|comfrey|valerian|dandelion|eyebright|henbane|wort|artemisia|thistle|belladonna|poppy|herb|\bleaf|grass/, 'm_leaf'], [/flower|rose\b/, 'm_flower_red'], [/seed/, 'm_seeds'], [/mushroom|toadstool/, 'm_mushroom'],
    [/arrow/, ARROW], [/\bbolts?$/, 'm_bolt'], [/rocket|missile/, 'm_rocket'], [/shell$|shells$/, 'm_rounds_red'], [/ammo|bullet|\bshot$/, 'm_ammo'], [/grenade/, 'm_grenade'], [/bomb|barrel/, 'm_bomb'],
    [/sphere(?! module)/, name => (/legend|ultimate|exotic/.test(name) ? 'm_orb_red' : /hyper|ultra/.test(name) ? 'm_orb_dark' : /giga/.test(name) ? 'm_pearl_gold' : /mega/.test(name) ? 'm_pearl_green' : 'm_orb_blue')], [/dragon ball/, 'm_pearl_gold'], [/module/, 'm_chip'],
    [/coin|groschen|gold bar/, 'm_coin'], [/ingot/, name => (/copper/.test(name) ? 'm_ingots_copper' : /gold/.test(name) ? 'm_ingots_gold' : 'm_ingots')], [/ore\b|coal|quartz|sulfur|stone\b/, 'm_chunk'], [/circuit|chip/, 'm_chip'], [/wood|timber|log\b/, 'm_timber'], [/fiber|cloth|linen|wool|leather$/, 'm_cloth'],
    [/hide|pelt|skin|fur\b/, 'm_hide'], [/feather/, 'm_feather'], [/horn|antler/, 'm_horn'], [/claw/, 'm_claw'], [/fang|tooth/, 'm_fang'], [/bone|skull/, 'm_bone'], [/scale/, 'm_scale'], [/shell|carapace/, 'm_shell'], [/entrails|gland|sac\b/, 'm_tear_purple'], [/fluid|oil\b|slime|gel/, 'm_vial_blue'],
    [/crystal|shard|paldium/, 'm_crystal_blue'], [/gem\b|jewel|orb\b|orbs\b|amber/, GEM], [/saddle|harness/, 'm_shackle'], [/whistle/, 'm_whistle'], [/bell/, 'm_bell_hand'], [/feed bag|pouch|\bbag\b|purse/, 'm_sack'], [/glider/, 'm_mantle'],
    [/pendant|necklace|amulet|talisman|charm/, 'm_pendant'], [/\bring\b/, RING], [/shield/, 'm_shield'], [/scouter/, 'm_shades'],
    [/capsule|medicine|remedy|pill|tonic/, 'm_med_bottle'], [/potion|schnapps|brew|decoction|elixir|cockerel|embrocation|poison|drink|liquid/, POTION], [/wine|beer|ale\b|vodka|sake|mead/, 'm_beer'], [/water|juice|milk|tea\b/, 'm_jug'],
    [/^egg|\begg\b/, 'egg_white'], [/bread|cake|dumpling|pie\b|pizza|pancake|bun/, 'm_cake'], [/cheese/, 'm_cheese'], [/berr|cherr/, 'm_berries'], [/apple|pear|plum|fruit/, 'm_apple'], [/meat|beef|pork|chicken|sausage|ham|bacon|mutton|steak|fish|herring|stew|soup|fried|burger|kebab/, 'm_meat'], [/honey|jam/, 'm_jar'],
  ];
  const FIND_USUAL = {
    weapons: 'm_sword', shields: 'm_shield', ammunition: 'm_ammo', armor: 'm_plate', 'clothes and jewelry': 'm_tunic', 'horse gear': 'm_shackle', potions: 'm_potion_dark', 'food and drink': 'm_meat_white', food: 'm_meat_white', 'herbs and materials': 'm_leaf', 'dice and tools': 'm_hammer',
    'keys and documents': 'key_brass', 'key items': 'key_brass', 'accessories, gliders and shields': 'm_pendant', materials: 'm_chunk', schematics: 'recipe', 'spheres, medicine and other items': 'm_med_bottle',
    'great swords': 'm_greatsword', 'sword and shields': 'm_sword', hammers: 'm_hammer', lances: 'm_lance', 'long swords': 'm_katana', 'switch axes': 'm_greataxe', gunlances: 'm_lance', 'dual blades': 'm_twinblade', 'hunting horns': 'm_horn', 'insect glaives': 'm_glaive', 'charge blades': 'm_axe',
    'light bowguns': 'm_crossbow', 'heavy bowguns': 'm_cannon', bows: 'm_bow', 'head armor': 'm_helm', 'chest armor': 'm_plate', 'arm armor': 'm_gauntlet', 'waist armor': 'm_skirt', 'leg armor': 'm_greaves',
    healing: 'm_leaf', upgrades: 'm_gem_purple', equipment: 'm_lamellar', techniques: 'm_star_gold', gifts: 'm_jewel', films: 'm_record', maps: 'recipe', books: 'm_book',
    tops: 'm_tunic', bottoms: 'm_trousers', gloves: 'm_glove', shoes: 'm_boots', accessories: 'm_shades', 'super souls': 'm_soul_gold', 'mix items': 'm_crystal_green', 'important items': 'm_medal', capsules: 'm_med_bottle',
    'skills: super': 'm_star', 'skills: ultimate': 'm_star_gold', 'skills: evasive': 'm_lightning', 'skills: awoken': 'm_fire', resources: 'm_gem_blue',
  };
  function findOf(item) {
    const [category, name] = [String(item.category || '').toLowerCase(), String(item.name || '').toLowerCase()];
    const usual = FIND_USUAL[category] || 'm_sack';
    if (/^weapons$/.test(category)) return first(HELD, name) || first(FINDS, name) || usual;
    if (/^(armor|clothes and jewelry|equipment)$/.test(category)) return first(GEAR, name) || first(FINDS, name) || usual;
    // The kind says it all: "Goku's Gi" of the shoes is a pair of shoes.
    if (/^(tops|bottoms|gloves|shoes|super souls|skills: .*|techniques|films|schematics|.* armor|great swords|sword and shields|hammers|lances|long swords|switch axes|gunlances|dual blades|hunting horns|insect glaives|charge blades|.* bowguns|bows)$/.test(category)) return usual;
    return first(FINDS, name) || usual;
  }

  // Silent Hill, Forza Horizon and Solo Leveling (0.7.2): the word of the name,
  // then the kind.
  const LATEST = /^(silent-hill|forza|solo-leveling)/;
  const KIND_FINDS: Record<string, [Rule[], string]> = {
    supplies: [[[/health drink/, 'm_jug_green'], [/syringe/, 'm_syringe'], [/handgun/, 'ammo_handgun'], [/shotgun/, 'ammo_shotgun'], [/rifle/, 'ammo_rifle']], 'm_medkit'],
    'weapons and tools': [[[/chainsaw/, 'm_saw'], [/radio/, 'm_remote'], [/flashlight/, 'm_torch'], [/pipe/, 'pipe'], [/handgun/, 'm_pistol'], [/shotgun/, 'm_shotgun'], [/rifle/, 'm_rifle'], [/plank/, 'm_club']], 'm_crowbar'],
    endings: [[[/key/, 'key_rust'], [/book/, 'm_book'], [/stone/, 'm_crystal_blue'], [/note/, 'm_scroll'], [/chrism/, 'm_jar'], [/goblet/, 'chalice']], 'm_pendant'],
    'strange photos': [[], 'm_photo'],
    maps: [[], 'map'],
    'notes and letters': [[[/diary|book/, 'm_book']], 'm_scroll'],
    'keys and puzzles': [[[/photo|x-ray/, 'm_photo'], [/coin/, 'm_coin_old'], [/lighter|matchbox/, 'm_lighter'], [/note/, 'm_scroll'], [/map/, 'map']], 'key_rust'],
    materials: [[[/shell/, 'm_shell'], [/water|blood|venom|liquid/, 'm_vial'], [/leather|hide|cloth|fur/, 'm_hide'], [/leg|claw|talon/, 'm_claw'], [/fang|tooth|teeth/, 'm_fang'], [/horn/, 'm_horn'], [/bone|skull/, 'm_bone'], [/scale/, 'm_scale'], [/branch|bud|wood/, 'm_root'], [/feather/, 'm_feather'], [/armor|plate/, 'm_part_frame'], [/heart|core|eye/, 'm_orb_red'], [/crystal|glow|gem/, 'm_crystal_purple'], [/ingot|metal|steel|iron/, 'm_ingots']], 'm_chunk'],
    weapons: [[...HELD], 'm_dagger'],
    outfits: [[], 'm_jacket'],
    emotes: [[], 'm_gesture'],
    profile: [[], 'm_medal'],
    titles: [[], 'm_star_gold'],
  };
  // A car has no picture of its own: one of five colours, always the same for it.
  const PAINTS = ['red', 'blue', 'yellow', 'white', 'green'];
  function latestOf(item) {
    if (/^(free cars|garage)$/i.test(item.category)) return `m_car_${PAINTS[[...String(item.name || '')].reduce((sum, letter) => sum + letter.charCodeAt(0), 0) % PAINTS.length]}`;
    const [rules, usual] = KIND_FINDS[String(item.category || '').toLowerCase()] || [[], 'm_sack'];
    return first(rules, String(item.name || '').toLowerCase()) || usual;
  }

  // The games of 0.7.3: the word of the name where it says something, then the kind.
  const NEWEST = /^(clair-obscur|ghost-of|dying-light|captain-tsubasa|midnight-suns|satisfactory)/;
  const NEWEST_FINDS: Rule[] = [
    [/ingot|^(rare )?metal$|^iron$|^steel$|^gold$/, name => (/copper/.test(name) ? 'm_ingots_copper' : /caterium|gold/.test(name) ? 'm_ingots_gold' : /steel|rare/.test(name) ? 'm_ingots_dark' : 'm_ingots')],
    [/\bore\b|bauxite|sulfur/, name => (/copper|bauxite/.test(name) ? 'm_chunk_red' : /caterium|sulfur/.test(name) ? 'm_chunk_gold' : 'm_chunk')], [/coal|coke/, 'm_coal'], [/powder$|silica/, name => (/gun|black|smokeless/.test(name) ? 'gunpowder' : 'm_powder')],
    [/wood$|bamboo|timber/, 'm_timber'], [/mycelia|agaric/, 'm_mushroom_brown'], [/flowers/, name => (/ghost/.test(name) ? 'm_flower_blue' : 'm_flower_red')], [/^leaves$|biomass|^plants$/, 'm_leaf'], [/remains/, 'm_bone'], [/protein|^(uncommon )?food$/, 'm_meat'], [/cloth|linen|silk/, 'm_cloth'], [/leather|hides?$/, 'm_hide'],
    [/shard|slug|sphere|somersloop|crystal|quartz|diamond|color of lumina|chroma|resplendent/, 'm_crystal_purple'], [/screw|gear|rotor|motor|frame|turbo|engine|brake|suspension|assembly|system/, 'm_gears'], [/plate|sheet|beam|casing|metal|scrap/, 'm_slab'], [/wire|cable|quickwire|string|rope/, 'm_spool'], [/rod\b|pipe|tube/, 'm_bar'],
    [/battery|batteries|power cell/, 'm_battery'], [/computer|circuit|electronic|processor|limiter|radio|oscillator|chip|server/, 'm_chip'], [/plastic|rubber|resin|fabric|rags|duct tape|gauze/, 'm_cloth'], [/concrete|cement|limestone|brick/, 'm_stone'], [/canister|fuel|packaged|tank|alcohol|bleach|turpentine/, 'm_barrel'],
    [/slug|mushroom|trumpet|shroom|algae|lichen|cordyceps/, 'm_mushroom'], [/knife|knives|shuriken/, 'm_knives'], [/medkit|health pack|bandage|energy bar/, 'm_medkit'], [/flashlight/, 'm_torch'], [/cigar|cigarettes|tobacco/, 'm_cigarettes'], [/coffee|wine|beer|drink/, 'm_mead'], [/jewel|earring|necklace|ring\b/, 'm_jewel'], [/watch\b/, 'm_wristwatch'],
    [/credits|gloss|money|token/, 'm_coin'], [/essence/, 'm_orbs_blue'], [/blueprint/, 'recipe'], [/^book/, 'm_book'], [/^comic/, 'm_cards'], [/candle/, 'm_candle'], [/snack|jelly|food|leaves/, 'm_cake'],
  ];
  const BLADES: Rule[] = [[/cleaver|machete|khopesh/, 'm_curved'], [/katana/, 'm_katana'], [/sword/, 'm_sword'], [/knuckle|brass/, 'm_knuckles'], [/pickaxe/, 'm_pommel_axe'], [/crowbar/, 'm_crowbar'], [/baton|police/, 'm_baton'], [/bat\b/, 'm_bat'], ...HELD];
  const NEWEST_USUAL: Record<string, [Rule[], string]> = {
    'melee weapons': [BLADES, 'm_club'], weapons: [BLADES, 'm_sword'], 'weapons of the heroes': [HELD, 'm_shield'], 'bows and crossbows': [HELD, 'm_bow'], firearms: [HELD, 'm_rifle'], 'firearms and bows': [HELD, 'm_pistol'], 'bows and firearms': [HELD, 'm_rifle'],
    equipment: [HELD, 'm_part_frame'], ammunition: [[[/arrow/, ARROW], [/bolt/, 'm_bolt'], [/dart|kunai/, 'm_knives'], [/smoke|bomb/, 'm_bomb'], [/powder/, 'gunpowder'], [/shotgun/, 'ammo_shotgun'], [/rifle/, 'ammo_rifle'], [/pistol|revolver|smg/, 'ammo_handgun'], [/nobelisk|grenade/, 'm_grenade']], 'm_ammo'],
    'throwables and tools': [[[/flare/, 'm_torch'], [/knife|axe|shuriken/, 'm_knives'], [/mine\b/, 'm_sticky'], [/molotov/, 'm_firebomb']], 'm_grenade'], 'throwables and shields': [[[/shield/, 'm_shield'], [/knife|axe|shuriken/, 'm_knives'], [/molotov/, 'm_firebomb']], 'm_grenade'],
    'medicine and potions': [[[/medkit/, 'm_medkit'], [/mushroom/, 'm_mushroom']], 'm_syringe'], 'potions and medkits': [[[/health|medkit/, 'm_medkit']], 'm_potion_green'], 'tools, medicine and boosters': [[[/medkit/, 'm_medkit'], [/flare/, 'm_torch'], [/knife/, 'm_knives'], [/explosive/, 'm_bomb']], 'm_med_bottle'],
    outfits: [[[/mask|head|hat|glasses|visor|face/, 'm_mask'], [/glove|bracer|hand/, 'm_glove'], [/shoe|boot/, 'm_boots'], [/legs|pants|trouser/, 'm_trousers']], 'm_jacket'], 'weapon mods and charms': [[[/charm/, 'm_pendant'], [/shock/, 'm_lightning'], [/heat|fire/, 'm_fire'], [/toxic/, 'm_vial_green'], [/freeze/, 'm_shard_blue'], [/bleed/, 'm_tear_red']], 'm_chip'], 'weapon upgrades': [[], 'm_part_gold'],
    valuables: [NEWEST_FINDS, 'm_jewel'], tokens: [[], 'm_coin_old'], 'paragliders and gear': [[[/parachute|paraglider/, 'm_mantle'], [/hook/, 'm_hooks'], [/flashlight/, 'm_torch'], [/binocular/, 'm_lens']], 'm_part_frame'], 'gear and special': [NEWEST_FINDS, 'm_hooks'], 'easter eggs and special': [NEWEST_FINDS, 'm_teddy'], 'buggy parts': [NEWEST_FINDS, 'm_gears'],
    'crafting parts': [NEWEST_FINDS, 'm_chunk'], 'crafting and valuables': [NEWEST_FINDS, 'm_chunk'], parts: [NEWEST_FINDS, 'm_part_frame'], 'ores and raw materials': [NEWEST_FINDS, 'm_chunk'], 'project parts': [[], 'm_part_gold'], radioactive: [[], 'm_crystal_green'], 'power slugs and alien objects': [NEWEST_FINDS, 'm_orb_dark'], 'food and creatures': [NEWEST_FINDS, 'm_berries'], ficsmas: [[], 'm_star_gold'],
    hairstyles: [[], 'm_cap'], haircuts: [[], 'm_cap'], glasses: [[], 'm_shades'], boots: [[], 'm_sneaker'], celebrations: [[], 'm_gesture'], moves: [[], 'm_lightning'], 'special moves': [[], 'm_fire'], 'kits and backgrounds': [[], 'm_tee'], music: [[], 'm_record'],
    'currencies and blueprints': [NEWEST_FINDS, 'm_coin'], reagents: [NEWEST_FINDS, 'm_leaf'], gifts: [NEWEST_FINDS, 'm_jewel'], 'recipes of combat items': [[], 'recipe'], colors: [[], 'm_powder'], 'photo booth': [[], 'm_photo'],
    pictos: [[], 'm_runestone_gold'], luminas: [[], 'm_runestone_blue'], materials: [NEWEST_FINDS, 'm_crystal_blue'], tints: [[], 'm_potion_red'], 'skills to unlock': [[], 'm_star'], journals: [[], 'm_book'], 'music records': [[], 'm_record'], 'key items': [[], 'key_brass'],
  };
  function newestOf(item) {
    const [rules, usual] = NEWEST_USUAL[String(item.category || '').toLowerCase().replace(/: .*$| not in the game$/, '')] || [NEWEST_FINDS, 'm_sack'];
    return first(rules, String(item.name || '').toLowerCase()) || usual;
  }

  // The games of 0.7.4: what the word of the name says, then the kind.
  const FRESH = /^(crimson-desert|kingdom-hearts-3|dragon-quest-3|aliens-fireteam-elite|rise-of-the-ronin)/;
  const ARMS: Rule[] = [
    [/katana|uchigatana|scabbard/, 'm_katana'], [/dagger|knife/, 'm_dagger'], [/rapier|needle/, 'm_rapier'], [/scimitar|sabre|cutlass|falchion|sickle/, 'm_curved'], [/boomerang|chakram/, 'm_chakram'],
    [/hammer|maul|mallet/, 'm_hammer'], [/mace|stalk|club|abacus|morning star|branch/, 'm_club'], [/axe|hatchet/, 'm_axe'], [/halberd|glaive|poleaxe/, 'm_halberd'], [/spear|\bpike|\blance|trident|banner|javelin/, 'm_spear'],
    [/whip/, 'm_whip'], [/claw/, 'm_claws'], [/knuckle|gauntlet|fist/, 'm_knuckles'], [/staff|wand|rod\b|cane/, 'm_staff_wood'], [/crossbow/, 'm_crossbow'], [/bow\b/, 'm_bow'],
    [/shotgun|blunderbuss/, 'm_shotgun'], [/cannon|blaster/, 'm_cannon'], [/musket|rifle/, 'm_rifle'], [/pistol/, 'm_pistol'], [/shackle/, 'm_shackle'], [/fan\b/, 'm_fan'], [/shield/, 'm_shield'],
    [/great|claymore|two-handed|double-edged|zweih/, 'm_greatsword'],
  ];
  const WEAR: Rule[] = [[/dress|robe|vestment|cassock/, 'm_robe'], [/shorts|swimsuit|bikini/, 'm_swimwear'], [/mail|plate|armou?r\b|cuirass/, 'm_lamellar'], [/leather|hide|fur/, 'm_hide'], [/clothes|attire|cloth|tunic|garb|suit/, 'm_tunic']];
  const HATS: Rule[] = [[/crown|tiara|circlet/, 'm_crown'], [/glasses|goggles|visor|blindfold|shades/, 'm_shades'], [/mask/, 'm_mask'], [/beanie|cap\b|hat\b|turban|bandana|hood|hairband|ears/, 'm_cap'], [/plume|sallet|plate/, 'm_helm_plume']];
  const TRINKETS: Rule[] = [[/\bring\b|signet/, name => RING(name)], [/necklace|choker|pendant|talisman|amulet|charm|rosary/, 'm_pendant'], [/bracer|anklet|bangle|belt/, 'm_bangle'], [/pin|medal|badge|star|crest/, 'm_medal'], [/shoes|boots|warmers|slippers/, 'm_boots'], [/earring/, 'm_pearl'], [/chain/, 'm_bangle']];
  const METAL: Rule[] = [
    [/ore\b|stalactite|rock|stone/, name => (/copper|iron/.test(name) ? 'm_chunk_red' : /gold/.test(name) ? 'm_chunk_gold' : 'm_chunk')], [/ingot|bar\b/, name => (/gold/.test(name) ? 'm_ingots_gold' : /copper/.test(name) ? 'm_ingots_copper' : 'm_ingots')],
    [/butterfly|moth/, 'm_butterfly'], [/beetle|roach|spider|cricket|mantis|dragonfly|bug\b/, 'm_insect'], [/gunpowder|powder|dust/, 'm_powder'], [/bone|antler|skull/, 'm_bone'], [/fang|tooth/, 'm_fang'], [/claw|talon/, 'm_claw'], [/horn/, 'm_horn'],
    [/hide|leather|fur|pelt/, 'm_hide'], [/feather/, 'm_feather'], [/scale/, 'm_scale'], [/cloth|web|silk|wool|thread|fabric/, 'm_cloth'], [/wood|timber|log\b|branch/, 'm_timber'], [/crystal|gem\b|diamond|ruby|sapphire/, 'm_crystal_blue'],
    [/ginseng|root/, 'm_root'], [/glass/, 'm_lens'], [/mushroom|chanterelle|truffle|portobello|morel|cap\b/, 'm_mushroom'], [/flower|wort|lily|rose|lavender|orchid/, 'm_flower_purple'], [/cog|gear|lubricant/, 'm_gears'],
  ];
  const TABLE: Rule[] = [
    [/mushroom|chanterelle|truffle|portobello|morel|porcini/, 'm_mushroom'], [/soup|potage|bisque|velout|consomm|stew|porridge|ratatouille|bourguignon/, 'm_cup'], [/tarte|cake|cheesecake|mousse|cr[eê]pe|bread|pie\b|fruit gel|souffl|berries au/, 'm_cake'], [/cheese/, 'm_cheese'],
    [/apple|pear\b|tomato|orange|peach|pomegranate|lemon/, 'm_apple'], [/raspberry|strawberry|cranberr|grape|berr|cherry/, 'm_berries'], [/blueberr/, 'm_berries_blue'], [/banana|corn|squash|zucchini|pumpkin|cornichon|olive/, 'm_fruit_yellow'],
    [/crab|lobster|scallop|mussel|clam|oyster|shrimp/, 'm_shell'], [/beer|wine|ale\b|liquor|juice|tea\b|coffee|milk|water/, 'm_jug'], [/meat|beef|veal|jerky|patt|sausage|ham\b|pork|duck|chicken|lamb|venison|filet|steak/, 'm_meat'],
    [/honey|oil\b|vinegar|sauce/, 'm_jar'], [/leaf|herb|lettuce|cabbage|bay|thyme|basil|salad|vegetable|chaya/, 'm_leaf'], [/seed|grain|wheat|rice\b|pepper|salt|saffron|spice/, 'm_seeds'], [/fish|bass|cod|burbot|trout|salmon|sole|caviar|carp|opaleye|eel|sevengil|shark|goby|perch|mackerel|tuna|pike|catfish|loach|snapper/, 'm_scale'], [/egg/, 'm_pearl'], [/garlic|onion|root|carrot|potato/, 'm_root'],
  ];
  const SHINE: Rule[] = [[/blaz|fire|burn/, 'm_shard_red'], [/frost|cold|ice/, 'm_shard_blue'], [/lightning|thunder/, 'm_shard_gold'], [/lucid|soothing|wellspring/, 'm_shard_green'], [/writh|twilight|betwixt|dark/, 'm_shard_dark']];
  const ELEMENT: Rule[] = [[/emp|electr|shock/, 'm_rounds_blue'], [/thermal|incendiar|fire/, 'm_rounds_red'], [/cryo|acid/, 'm_rounds_green'], [/ammo/, 'm_ammo'], [/mine\b/, 'm_sticky'], [/grenade/, 'm_grenade'], [/heal|med|adrenaline|stim/, 'm_medkit'], [/turret|drone|flare/, 'm_part_frame']];
  const MODS: Rule[] = [[/magazine/, 'm_mag'], [/muzzle|suppress/, 'm_suppressor'], [/barrel/, 'm_barrel'], [/optic|sight|scope/, 'm_lens'], [/stock|grip|handle/, 'm_grip'], [/armature|overclock/, 'm_gears'], [/laser/, 'm_trigger']];
  const HOUSE: Rule[] = [[/chest|crate|box|cabinet|wardrobe|drawer|shelf|closet/, 'm_chest'], [/lamp|lantern|candle|chandelier|torch|light/, 'm_candle'], [/bowl|cup|mug|plate|dish|tea/, 'm_cup'], [/bottle|jar|pot\b|vase|urn|barrel/, 'm_jar'], [/book/, 'm_book'], [/rug|carpet|curtain|cloth|bed|cushion|pillow|tapestry|banner/, 'm_cloth'],
    [/painting|art|portrait|picture|map/, 'm_photo'], [/flower|plant|tree|bush|bonsai|grass|hedge/, 'm_flower_red'], [/statue|sculpture|bust|stone|well|fountain|brick/, 'm_stone'], [/clock/, 'm_wristwatch'], [/bell/, 'm_bell'], [/drum|lute|harp|piano|instrument/, 'm_drum'], [/mirror|glass/, 'm_mirror'], [/shield|armou?r/, 'm_shield'], [/sword|weapon/, 'm_sword'], [/teddy|doll|toy/, 'm_teddy']];
  const PELLETS: Rule[] = [[/arrow/, 'm_arrow'], [/cannonball|shell|ball/, 'm_bomb'], [/bullet|shot/, 'm_rounds'], [/spear/, 'm_spear'], [/berr/, 'm_berries'], [/grenade|bomb|mine/, 'm_grenade'], [/knife|needle/, 'm_knives']];
  const FRESH_KINDS: Record<string, [Rule[], string]> = {
    'abyss gear': [[[/judgment|flame|fire/, 'm_runestone_red'], [/frost|ice|torrent|water/, 'm_runestone_blue'], [/lightning|shock|storm/, 'm_runestone_gold'], [/heal|recovery|life|vital/, 'm_runestone_green']], 'm_gem_purple'],
    'alchemy material': [METAL, 'm_leaf'], 'alchemy result': [[[/water/, 'm_vial_blue'], [/lesser/, 'm_potion_green'], [/greater/, 'm_potion_purple']], 'm_potion_red'], animal: [[[/bird|plover|wheatear|sparrow|finch|owl|crow|duck|gull/, 'm_feather']], 'm_hide'], bait: [[], 'm_sack'],
    'body armour': [WEAR, 'm_lamellar'], cloak: [[], 'm_mantle'], 'crafting and refinement material': [METAL, 'm_chunk'], 'cultivation item': [[], 'm_seeds'], currency: [[[/bar/, 'm_ingots_gold'], [/pouch/, 'm_bag_hand'], [/cogwheel|lubricant/, 'm_gears']], 'm_coin'],
    dagger: [[], 'm_dagger'], earring: [[], 'm_pearl'], eyewear: [HATS, 'm_shades'], feed: [[[/hay|beet/, 'm_grass'], [/tonic|stimulant/, 'm_potion_yellow']], 'm_cube'], footwear: [[], 'm_boots'], furniture: [HOUSE, 'm_timber'], gloves: [[], 'm_glove'], headgear: [HATS, 'm_helm'],
    'horse tack': [[[/champron/, 'm_mask'], [/shoe/, 'm_ingots']], 'm_hide'], ingredient: [TABLE, 'm_leaf'], ingredients: [TABLE, 'm_leaf'], mask: [[], 'm_mask'], 'mount equipment': [[[/egg/, 'm_pearl']], 'm_hide'], necklace: [[], 'm_pendant'],
    'one-handed weapon': [ARMS, 'm_sword'], 'other weapons': [ARMS, 'm_club'], pack: [[], 'm_bag_hand'], 'pet equipment': [[...HATS, [/outfit|armou?r/, 'm_tunic']], 'm_cloth'], projectile: [PELLETS, 'm_arrow'], provisions: [TABLE, 'm_cup'], 'ranged weapon': [ARMS, 'm_bow'], ring: [[], 'm_ring_gold'], shield: [[], 'm_shield'],
    tool: [[[/lantern/, 'm_torch'], [/axe/, 'm_axe'], [/rake|hoe|shovel|rod|broom|net/, 'm_timber'], [/hammer|pickaxe/, 'm_hammer'], [/bottle|can\b/, 'm_jar'], [/knife|shear|scissor/, 'm_scissors']], 'm_screwdriver'], 'two-handed weapon': [ARMS, 'm_greatsword'], 'unpackaged trade good': [[...METAL, ...TABLE], 'm_chest'],
    consumables: [[...ELEMENT, [/hi-|mega-potion|megalixir/, 'm_potion_green'], [/potion/, 'm_potion_green'], [/ether|refocuser/, 'm_potion_blue'], [/elixir/, 'm_potion_purple'], [/panacea/, 'm_potion_yellow']], 'm_potion_red'],
    'tents and boosts': [[[/boost/, 'm_star_gold']], 'm_cloth_white'], keyblades: [[], 'key_brass'], staves: [[[/hammer|maul/, 'm_hammer']], 'm_staff_wood'], shields: [[], 'm_shield'], 'weapons of the guests': [ARMS, 'm_sword'], armour: [[...WEAR, ...TRINKETS], 'm_lamellar'], accessories: [TRINKETS, 'm_amulet'],
    dishes: [TABLE, 'm_cup'], 'key items': [[[/key$|^key/, 'key_brass'], [/map/, 'map'], [/red orb/, 'm_orb_red'], [/silver orb/, 'm_orb_white'], [/green orb/, 'm_orbs_green'], [/yellow orb/, 'm_pearl_gold'], [/purple orb/, 'm_orb_dark'], [/orb/, 'm_orb_blue'], [/phone/, 'm_phone'], [/report|how to|secret|words|battle|building|letter|writ/, 'm_scroll'], [/bone/, 'm_bone'], [/drop|tear/, 'm_tear_blue'], [/binder|heart/, 'm_gem_red'], [/dust/, 'm_powder']], 'm_chest'],
    'gummi blocks and prizes': [[], 'm_cube'], 'synthesis materials': [[[/gem\b|stone|crystal/, name => (/blaz/.test(name) ? 'm_gem_red' : /frost/.test(name) ? 'm_gem_blue' : /lightning/.test(name) ? 'm_gem_yellow' : /twilight|writh|betwixt/.test(name) ? 'm_gem_purple' : 'm_gem_green')], ...SHINE, [/orichalcum|adamantite|mythril/, 'm_ingots'], [/fluorite|damascus/, 'm_chunk_green']], 'm_shard'],
    weapons: [ARMS, 'm_sword'], helmets: [HATS, 'm_helm'], items: [[[/herb|leaf/, 'm_leaf'], [/seed|nut/, 'm_seeds'], [/wing|feather/, 'm_feather'], [/water|coagulant|balm|tonic/, 'm_vial_blue'], [/medal/, 'm_medal'], [/code|book|look|almanac|guide|manual/, 'm_book'], [/pill|medicine|salve/, 'm_pills']], 'm_potion_green'], materials: [METAL, 'm_chunk'], gear: [[], 'm_lamellar'],
    other: [[[/^copper$|silver|coin/, 'm_coin'], [/letter|note|report|contract|document|map\b|order|poster/, 'm_scroll'], [/artifact|relic|abyss/, 'm_gem_purple'], [/key\b/, 'key_brass'], [/book|journal|diary/, 'm_book'], ...METAL], 'm_sack'],
    attachments: [MODS, 'm_part_frame'], 'challenge cards': [[], 'm_cards'], 'class perks': [[], 'm_chip'], 'weapon perks': [[], 'm_star'], decals: [[], 'm_paper_emblem'], emotes: [[], 'm_gesture'], intel: [[], 'm_cassette'], outfits: [[], 'm_jacket'], 'weapon colours': [[], 'm_spray'], 'outfit patterns': [[], 'm_cloth'],
  };
  function freshOf(item) {
    const [rules, usual] = FRESH_KINDS[String(item.category || '').toLowerCase()] || [METAL, 'm_sack'];
    return first(rules, String(item.name || '').toLowerCase()) || usual;
  }

  // Function = Model Of
  // The picture of an item: a name that always exists among our models.
  function modelOf(item, game = '') {
    if (ADVENTURE.test(game)) return adventureOf(item);
    if (GEARED.test(game)) return findOf(item);
    if (LATEST.test(game)) return latestOf(item);
    if (NEWEST.test(game)) return newestOf(item);
    if (FRESH.test(game)) return freshOf(item);
    if (game === 'hogwarts-legacy') return first(WIZARD, String(item.name || '').toLowerCase()) || 'm_sack';
    if (game === 'gta-6') return cityOf(item);
    if (game === 'gta-5') return first(LOS_SANTOS, String(item.name || '').toLowerCase()) || LOS_SANTOS_KINDS[item.category] || 'm_sack';
    if (game.startsWith('gta-')) return first(TRILOGY, String(item.name || '').toLowerCase()) || 'm_pistol';
    if (game.startsWith('devil-may-cry')) return first(DEMONS, String(item.name || '').toLowerCase()) || 'm_sack';
    if (game === 'witcher-3') return continentOf(item);
    if (game.startsWith('god-of-war')) return norseOf(item);
    if (game === 'sekiro') return ashinaOf(item);
    const [category, name] = [String(item.category || '').toLowerCase(), String(item.name || '').toLowerCase()];
    if (/^(armor|armour|headgear|bracers|leg armour|costumes)$/.test(category)) return armour(category, name, item);
    if (/relics$/.test(category) || (category === '' && /scene|chalice/.test(name))) {
      const shade = String(item.color || colour(name, ['red', 'blue', 'yellow', 'green'], 'blue')).toLowerCase();
      return `m_relic_${/deep/.test(category + name) ? 'dark_' : ''}${['red', 'blue', 'yellow', 'green'].includes(shade) ? shade : 'blue'}`;
    }
    if (/^(weapons|bows|catalysts|shields|phantom edges)$/.test(category)) {
      if (category === 'phantom edges') return first([[/axe/, 'm_greataxe'], [/gauntlet/, 'm_knuckles'], [/bastion/, 'm_shield_great'], [/beads/, 'm_beads'], [/bell/, 'm_bell_hand'], [/goldblaze/, 'm_cannon_gold'], [/blaze|mane/, 'm_fire'], [/bashpole/, 'm_hammer'], [/summon/, 'm_medal'], [/deluge/, 'm_staff_loong'], [/ink cut/, 'm_sword_dark'], [/wolfjaw/, 'm_mask_beast'], [/guillotine/, 'm_chakram'], [/wagon/, 'm_chest'], ...WEAPONS], name) || 'm_sword';
      return first(WEAPONS, name) || BY_KIND[icons.iconOf(item)] || 'm_sword';
    }
    if (/arrows/.test(category)) return /bolt/.test(name) ? 'm_bolt' : ARROW(name);
    if (/handles/.test(category)) return 'm_handle';
    if (/blades/.test(category)) return first(WEAPONS, name) || 'm_blade';
    if (/^legion/.test(category)) return first(LEGION, name) || 'm_arm';
    if (/defense/.test(category)) return first(PARTS, name) || 'm_part_frame';
    if (/^rings$/.test(category)) return /seal|crest|covenant|blade of|sentinels|faithful|guardian/.test(name) ? 'm_ring_seal' : /iron|steel|stone(?!plate)|rust|knuckle|lead/.test(name) ? 'm_ring_iron' : RING(name);
    if (/^amulets$/.test(category)) return /boss/.test(name) ? 'm_talisman_red' : /def|resist/.test(name) ? 'm_talisman_green' : /atk/.test(name) ? 'm_talisman' : /stat/.test(name) ? 'm_talisman_blue' : 'm_amulet';
    if (/talismans|curios|accessories/.test(category)) return first(JEWELS, name) || (category === 'curios' ? 'm_pendant' : TALISMAN(name));
    if (/vessels/.test(category)) return first([[/mantle/, 'm_mantle'], [/wind/, 'm_pearl_gold'], [/needle/, 'm_needle'], [/fan/, 'm_fan_leaf']], name) || 'm_jar';
    if (/ashes of war/.test(category)) return 'm_ember';
    if (/^(spells|sorceries|incantations)$/.test(category)) return first(SPELLS, name) || (category === 'incantations' ? 'm_star_gold' : 'm_star');
    if (/gesture/.test(category)) return 'm_gesture';
    if (/spirit ashes/.test(category)) return first(SPIRITS, name) || 'm_ash_urn';
    if (/^spirits$/.test(category)) return /bull|tiger|wolf|rat\b|bat\b|civet|falcon|snake|patroller/.test(name) ? 'm_spirit_gold' : 'm_spirit';
    if (/boss souls|demon souls/.test(category)) return 'm_soul_boss';
    if (/^souls$/.test(category)) return SOUL(name);
    if (/^gems$/.test(category)) return GEM(name);
    if (/seeds/.test(category)) return 'm_seeds';
    if (/^drinks$/.test(category)) return first(DRINKS, name) || 'm_jug';
    if (/^gourds$/.test(category)) return first(GOURDS, name) || 'm_gourd';
    if (/pill\b/.test(name)) return first(PILLS, name) || 'm_pills_white';
    if (/ashes and bones/.test(category) && !/bone/.test(name)) return 'm_ash_urn';
    if (/books and records/.test(category) && !/flower/.test(name)) return /^book|codex/.test(name) || /^(the|a) /.test(name) ? 'm_book' : 'recipe';
    const found = first(GOODS, name);
    if (found) return found;
    if (/ashes( \+\d+)?$|soldier|knight|warrior|page\b|, |finlay|tiche|lhutel|latenna|florissax|hugues|jol|kristoff|oleg|engvall|puppets?|meera|carmaan|yosh|swordstress/.test(name) && /other goods|dlc|bell/.test(category)) return 'm_ash_urn';
    return first([[/key/, 'key_brass'], [/upgrade|material|inorganic/, 'm_stone'], [/animal|meat/, 'm_meat'], [/plant|ingredient|soak/, 'm_leaf'], [/medicine|consumable|perfume/, 'm_potion_dark'], [/treasure/, 'm_gem_yellow'], [/tome|scroll/, 'm_scroll'], [/covenant/, 'm_medal'], [/skin/, 'm_mask_beast'], [/pate/, 'm_effigy']], category) || 'm_sack';
  }

  return { modelOf, modernOf };
});
