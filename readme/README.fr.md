<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Téléchargez les sauvegardes de votre PS5 sur votre PC et renvoyez-les, sans jailbreak.**

[![Total downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?style=for-the-badge&label=downloads&logo=github&color=2ea44f)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)
[![Latest release downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?style=for-the-badge&label=latest%20release&logo=github&color=0a84ff)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?style=for-the-badge&label=version&color=8a5cf6)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)

[![Windows](https://img.shields.io/badge/Windows-0078D4?style=flat-square&logo=windows&logoColor=white)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![macOS](https://img.shields.io/badge/macOS-000000?style=flat-square&logo=apple&logoColor=white)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Linux](https://img.shields.io/badge/Linux-FCC624?style=flat-square&logo=linux&logoColor=black)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Android](https://img.shields.io/badge/Android-3DDC84?style=flat-square&logo=android&logoColor=white)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![iOS](https://img.shields.io/badge/iOS%20%2F%20iPadOS-007AFF?style=flat-square&logo=apple&logoColor=white)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue?style=flat-square)](../LICENSE)
[![Based on GarlicTransfer](https://img.shields.io/badge/based%20on-GarlicTransfer%200.4.38-8a5cf6?style=flat-square)](https://github.com/earthonion/GarlicTransfer)

[![Support me on Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/rival960)

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | **Français** | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Traduction du [README anglais](../README.md), qui fait foi en cas de différence.*

GarlicTransfer Enhanced est un fork de [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
d'earthonion. Il dialogue avec la PS5 par le protocole Data Transfer de Sony
pour télécharger les conteneurs de sauvegarde sur un PC, les modifier et les
renvoyer vers une console au dernier firmware. Les clés PPR viennent des
workers bénévoles de GarlicSaves ou de votre propre PS5 jailbreakée.

> [!NOTE]
> **La PS5 doit être au dernier firmware.** N'utilisez pas avec cet outil un DNS
> qui bloque les serveurs de Sony (même remarque que pour GarlicTransfer).

> [!IMPORTANT]
> C'est un logiciel de recherche. **Sauvegardez vos saves avant tout envoi.** Un
> envoi peut écraser ou supprimer des données sur la console, et la procédure
> vous demande d'abord de supprimer les saves d'origine. La page **Aide** de
> l'application explique pourquoi.

> [!NOTE]
> GarlicTransfer Enhanced s'installe à côté du GarlicTransfer officiel. Au
> premier lancement, il copie vos réglages GarlicTransfer, les noms de comptes
> enregistrés et les appairages PS5. Les saves vont dans
> `Documents/GarlicTransferEnhanced` ; la page Bibliothèque propose de copier
> celles de `Documents/GarlicTransfer` (les originaux sont gardés). Autorisez
> la nouvelle installation une fois dans **Paramètres → Oracle**.

<p align="center">
  <img src="../docs/images/console-classic.webp" alt="Console page: PS5 list with names, pairing and the Getting started checklist (Garlic Classic skin)" width="49%">
  <img src="../docs/images/upload-classic.webp" alt="Upload page: saves grouped by account, Refresh users, external save with PS5 or PS4 game ID" width="49%">
</p>
<p align="center">
  <img src="../docs/images/help-classic.webp" alt="Help page with search and questions grouped by topic" width="49%">
  <img src="../docs/images/console-chill-onion.webp" alt="Console page with the Chill Onion skin" width="49%">
</p>
<p align="center">
  <img src="../docs/images/save-editor-items.webp" alt="Save Editor" width="49%">
  <img src="../docs/images/guided-save.webp" alt="Guided Save" width="49%">
</p>

## Ce qu'ajoute Enhanced

Par rapport à GarlicTransfer 0.4.38. Les versions d'Enhanced suivent la
numérotation de GarlicTransfer et restent au-dessus de sa dernière version : la
première est donc la **0.4.30**.

- **Pensé pour les débutants**
  - Garlic Classic est le skin par défaut.
  - Une liste « Pour commencer » sur la page Console, des étapes « Comment ça
    marche » sur Téléchargement et Envoi, et une page **Aide** avec recherche
    (premier transfert, sécurité, GarlicSaves, OFW et JB, saves PS4, Account
    ID, messages courants) et un formulaire **Signaler un problème** qui
    exporte un rapport de bug sans données personnelles.
  - Un assistant sur la page Envoi pour remplacer une save déjà présente sur
    la PS5 (garder une copie, la supprimer sur la PS5, l'envoyer).
  - Un journal d'activité lisible et en couleurs : chaque étape du transfert
    en mots simples (liste des saves reçue, prêt à télécharger, saves
    envoyées, la PS5 ferme Data Transfer), une phrase claire pour les erreurs
    courantes, les lignes du protocole seulement avec « Afficher les détails
    techniques ».
  - Les confirmations dans une fenêtre de l'application, aux couleurs du skin,
    au lieu des boîtes de dialogue Windows.
  - L'interface en 25 langues.
- **Les saves gardent leur date** : une save envoyée sur la PS5 affiche sa
  vraie date, plus le 1/1/1970, et un téléchargement garde la date de la PS5
  sur le fichier.
- **Saves PS4 externes avec leur clé** : **Ajouter une save externe…** prend la
  save et son `.bin` ensemble, et ajoute seul le `.bin` placé à côté de la save
  choisie, aussi quand vous la glissez dans la fenêtre.
- **Un appairage qui attend la file** : **Paramètres → L'appairage attend
  jusqu'à** 5 à 30 minutes, sur PC, Android et iOS ; une longue file
  GarlicSaves ne l'interrompt plus.
- **Envoyer un par un** : chaque save est un transfert à part, un échec
  n'arrête pas les suivantes, et l'Historique regroupe la file.
- **Comparer avec la Bibliothèque** après Parcourir (seulement sur la PS5,
  seulement sur ce PC, sur les deux) avec **Télécharger ce qui manque** ;
  filtres de la Bibliothèque (PS5 / PS4, taille) et tri ; l'étoile et la note
  d'une save dans la liste de la Bibliothèque et dans l'Historique.
- **Mode testeur** dans l'Aide pour ceux qui testent les nouvelles versions
  (voir la [fiche testeur](../tests/TESTING-COMMUNITY.md)) ; sur un Chromebook,
  l'application explique que la PS5 ne peut pas joindre les applis Linux et
  propose l'application Android.
- **File gratuite GarlicSaves en direct** : une ligne sur Téléchargement,
  Envoi et Aide indique si la file gratuite est fermée, ouverte ou pleine, et
  quand une file pleine rouvre ; les cartes passent au vert à la réouverture.
  Tant qu'elle est fermée, les transferts s'arrêtent tout de suite avec un
  message clair (les membres Priority Queue continuent). **Paramètres → Oracle
  → Configurer une PS5 jailbreakée…** envoie le helper sur une PS5
  jailbreakée, teste ses clés et ses services de sauvegarde, puis y bascule
  l'application.
- **La PS5 est introuvable ?** L'Aide vérifie en cinq étapes (même réseau que
  la PS5, pare-feu, ports libres, IPv6 link-local, VPN), chacune en vert,
  orange ou rouge avec son action, ainsi que la PS5 à son adresse ; sous
  Windows, **Réparer le réseau** corrige les causes habituelles (un Annuler
  dans la fenêtre du pare-feu Windows, un réseau Public, d'anciennes règles
  des versions portables) avec une seule validation administrateur. Quand le
  routeur bloque les recherches sur tout le réseau, l'application interroge
  chaque adresse. Voir [docs/network-setup.md](../docs/network-setup.md).
- **Des erreurs qui disent quoi faire** : un titre simple et les étapes, dans
  la langue de l'interface, et une réponse de l'Aide sur les erreurs
  courantes ; **Un code sur l'écran de la PS5 ?** explique un code PS5 tapé
  dans l'Aide, avec un lien vers la
  [recherche d'erreurs GarlicSaves](https://garlicsaves.com/tools/error-lookup).
  Le journal d'activité est aussi enregistré sur le disque, un fichier par
  lancement, et un plantage est signalé au démarrage suivant.
- **Les mises à jour s'installent seules** (setup Windows, exe portable
  Windows, AppImage / .deb Linux, macOS) : l'application télécharge la nouvelle version,
  vérifie sa somme de contrôle, l'installe et redémarre.
- **Suit la PS5** : après chaque transfert et toutes les 30 secondes au repos,
  l'application vérifie que la PS5 choisie répond toujours, donc l'appairage
  remarche juste après un redémarrage de la PS5.
- **Démarre plus vite et prend moins de place** : depuis la 0.6.0,
  l'application est faite avec Tauri, Rust et TypeScript au lieu d'Electron.
  L'exe portable Windows est passé de 113 Mo à 26 Mo.
- **Plus d'envois bloqués** : une fois les saves envoyées, une PS5 qui ferme
  Data Transfer termine l'envoi au lieu de bloquer l'application avec
  « another transfer is already running ». La console que l'application
  émule pendant un transfert n'apparaît plus comme une deuxième PS5.
- **Sauvegarder et envoyer plus vite** : **Sauvegarder toutes les saves** en
  un clic, et glissez un fichier de save, un dossier ou un ZIP sur la page
  Envoi, même avant Préparer l'envoi. Tout nom de fichier envoyé par la PS5
  est gardé (Phasmophobia, « .txt », « .json »…), pas seulement quelques
  suffixes connus. Les saves externes acceptent un ID de jeu PS5 (PPSA) ou
  PS4 (CUSA) et affichent leurs fichiers et leur taille ; un ZIP peut ranger
  ses fichiers dans un dossier. Revenir sur Téléchargement pendant qu'un
  envoi est préparé garde la liste des saves ouverte.
- **Une liste d'envoi logique** : les saves sont groupées par utilisateur
  PS5, les saves de la Bibliothèque d'un autre compte sous le nom de ce
  compte, et **Actualiser les utilisateurs** lit un utilisateur qui vient
  d'être ajouté sur la PS5.
- **Historique** de chaque téléchargement et envoi (PS5, utilisateur, saves,
  heure, raison d'un échec) avec **Télécharger / Renvoyer ces saves**.
- **Vos PS5, vos noms** : un nom et une couleur pour chaque PS5, et l'**état
  de GarlicSaves** (jobs en attente dans votre file, workers en ligne) dans la
  barre latérale, avec un panneau de statistiques complet à un clic,
  actualisé toutes les 5 secondes : la file gratuite (jobs en attente face à
  sa limite de 500, en rouge quand elle est pleine ou fermée) ou, avec la
  Priority Queue, vos jobs prioritaires, plus tous les chiffres de
  GarlicSaves. La barre latérale et le panneau montrent la même file.
- **Erreurs PS5 expliquées** : quand la PS5 termine un transfert sur une
  erreur, le journal et une fenêtre montrent son code (comme NW-102264), ce
  qu'il veut dire et quoi faire. L'envoi d'une save re-signée pour un autre
  compte demande d'abord confirmation.
- **Réglages vers un autre PC** (export et import, jamais la clé GarlicSaves
  ni les appairages), tout **Account ID ajouté à la main**, des raccourcis
  clavier et un journal avec recherche et filtres.
- **Bibliothèque sur n'importe quel disque** : une Bibliothèque sur un disque
  FAT32 ou exFAT (clé USB, carte SD) fonctionne ; les saves y sont copiées
  quand le disque ne sait pas lier les fichiers.
- **Correctifs envoyés en amont**
  - « Remember PS5 pairing » : un appairage refusé par la PS5 est mis de côté
    et l'application appaire de nouveau, au lieu d'échouer à chaque lancement
    avec « download backend exited with status 1 »
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), dans GarlicTransfer 0.4.23).
  - L'envoi n'échoue plus avec « save manifest for entry … contains no
    files » quand la PS5 a renuméroté ses saves après votre téléchargement
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), via [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - Les builds macOS embarquent leur propre Python, et l'autorisation d'une
    installation marche même quand le navigateur ne s'ouvre pas
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **Priority Queue GarlicSaves dans les Paramètres** : voyez si votre compte
  a la priorité, la formule, les jours restants, la date de fin et le
  renouvellement, et prenez-la, renouvelez-la, gérez-la ou annulez-la dans
  une fenêtre de l'application, comme la carte de soutien de l'app iPhone.
- **Erreurs d'oracle de clés claires** : quand GarlicWorker sur une PS5
  jailbreakée n'envoie aucune clé (« 0/40 bytes »), l'application nomme
  l'oracle de clés et dit de le vérifier ou de réactiver **Utiliser l'oracle
  distant** ; Paramètres → Oracle indique d'où viennent les clés quand il est
  désactivé.
- **Android** : une seule clé de signature pour toutes les versions (les
  mises à jour s'installent par-dessus depuis la 0.5.0), son propre ID
  d'application à côté de celui d'upstream, **Tout sauvegarder** dans un ZIP
  et retour, des téléchargements qui continuent écran éteint, et un APK de
  1,4 Mo.
- **Android** : l'étape du bouton power marche sur les firmwares PS5 14.40 et
  suivants, et les **Détails techniques** du journal de session (avec
  **Copier le journal**) montrent où un transfert s'arrête.
- **Android pour les débutants** : une page **Aide** explique chaque étape
  avec des captures annotées ; sur un téléphone rooté, **Accorder le root**
  ouvre la demande Magisk, KernelSU ou APatch dont l'envoi a besoin ; les PS5
  sont trouvées même depuis une VM Android (PS5 mémorisées, puis chaque
  adresse du réseau).
- **Envoi en IPv4** vers une PS5 hardware ID 3 dont la carte réseau n'a pas
  d'IPv6 ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Jobs GarlicSaves plus stables** : un serveur occupé ou brièvement
  injoignable ne termine plus la session Data Transfer. Les requêtes sont
  réessayées, limitées dans le temps, et les pages d'erreur HTML sont
  réduites à une ligne lisible.
- **Tourne à côté de l'application officielle** avec son propre dossier de
  données, ses installateurs et son canal de mise à jour ; il importe vos
  réglages une fois et ne propose jamais une version upstream comme « mise à
  jour ».
- **Carte de soutien dans les Paramètres** avec les pages Ko-fi des personnes
  derrière le projet.
- **Diagnostic** : `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) compare deux
  téléchargements de la même save, avec l'organisation actuelle `Saves/` +
  `Transfer-Metadata/`.
- **Port iOS natif** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alpha) et port Android, à côté de
  l'application de bureau.
- **Pour les développeurs** : `npm run verify` (vérification de syntaxe,
  ESLint, contrôle des globales partagées du renderer, tests Node, Python et
  du worker natif), un [guide d'architecture](../docs/ARCHITECTURE.md) et un
  [journal des modifications](../CHANGELOG.md).

## Fonctionnalités

- Trouver les consoles PS5 du réseau, ou saisir une adresse IP à la main.
- Appairer une PS5 une fois, puis parcourir ses saves depuis l'écran
  d'accueil.
- Télécharger une ou plusieurs saves ; garder la session ouverte pour la
  suite.
- Envoyer plusieurs saves d'un coup à l'utilisateur choisi.
- Bibliothèque locale avec recherche, import, export et export ZIP déchiffré.
- Éditeur de saves : déchiffrer, modifier les fichiers, chiffrer, re-signer
  pour un autre compte, ReRegion.
- **Sauvegardes cloud** (PC, Android, iOS) : les membres de la Priority Queue de GarlicSaves ont
  25 Go pour garder leurs saves chiffrées en ligne, sans PlayStation Plus. Les
  fichiers vont chez GarlicSaves, jamais chez Sony.
- **Choisir ses saves** : sur la page Téléchargement, « Choisir les saves… »
  affiche les saves d’un jeu et ne télécharge que celles que vous voulez. Des
  **guides animés** montrent quoi faire sur la PS5, et la **barre de
  progression** du haut (aussi sur Android et iOS) suit chaque étape.
- Page **Save Editor** : Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (saves PS4 et PS5). Attributs,
  tous les objets avec une image 3D, coffre de stockage, boss, compétences, et
  des changements rapides : mode dieu, munitions infinies, ce que demande un
  trophée. Chaque changement est listé et peut être annulé avant l'écriture.
  D'après les éditeurs de [@sekhnat](https://github.com/sekhnat),
  [@Noxde](https://github.com/Noxde), [@NotHGM](https://github.com/NotHGM) et
  [@alfizari](https://github.com/alfizari) ; les autres sont les nôtres, voir
  [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI** : les voitures du garage en 3D (ajout, pièces, finition,
    plaque) et l’apparence d’autres personnages. **God of War** : runes aux
    stats modifiables. **Bloodborne** : gemmes de sang, Gem Forge, calices.
  - **GTA V** : argent, armes, tenues, 809 véhicules (ceux de GTA Online
    aussi) avec peinture et pièces, missions, Étrangers et détraqués, mode
    Réalisateur.
  - Les saves de la Bibliothèque sont rangées par compte et par emplacement,
    avec le pseudo de l’utilisateur PS5.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). C’est une version modifiée, pas l’officielle : son auteur ne la fait pas, ne la vérifie pas et n’en assure pas le support.
- Page **Save guidée** : remplacez une save de la PS5 par une save de la
  communauté (Save DB de GarlicSaves) ou par la vôtre, avec une sauvegarde de
  l'originale d'abord. Avec un worker local (une PS5 jailbreakée), tout reste
  sur votre réseau, sans compte GarlicSaves ; seule la recherche des saves de
  la communauté contacte GarlicSaves, et seulement quand vous la demandez.
- Skins (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic)
  et modules de la communauté, voir [SKINS.md](../docs/SKINS.md).
- Interface en 25 langues : English, Čeština, Dansk, Deutsch, Ελληνικά,
  Español, Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어,
  Norsk bokmål, Nederlands, Polski, Português (Brasil et Portugal), Română,
  Русский, Svenska, Türkçe, Українська, 简体中文 et 繁體中文.
- Noms des jeux PS4/PS5 hors ligne grâce à
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds : la liste, en lecture seule, des objets de la boîte,
  des sacoches et des équipements de chaque chasseur, quand vous ouvrez
  `data001Slot.bin` dans l'éditeur de saves
  ([#73](https://github.com/earthonion/GarlicTransfer/pull/73), sans
  l'assistant Ollama).

## Téléchargement

La dernière version est sur la [page des releases](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest) :

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| Système | Fichier |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (installateur) ou `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (sans installation, à lancer depuis n'importe quel dossier ; le premier lancement d'une version la décompresse une fois, les suivants sont immédiats) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (l'envoi demande le root) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alpha, signé ad hoc : à installer avec SideStore, AltStore, Sideloadly ou iloader) |

L'application iOS est construite depuis [`ios/`](../ios/README.md). [@jxzvyy](https://github.com/jxzvyy) (jxz4y à l'origine) l'a commencée et a arrêté d'y travailler en décembre 2026 : elle est maintenue ici depuis la version 0.6.4 ([guide du mainteneur](../ios/MAINTAINER_GUIDE.md)). Elle porte le même numéro de version que les autres applications et trouve ses mises à jour dans les versions de ce dépôt. Angel Garlic et Enhanced Garlic sont disponibles comme icônes alternatives.

> **Vous venez de la 0.6.3 ou d'une version plus ancienne ?** Installez une fois la 0.6.4 par-dessus : l'application cherchait ses mises à jour dans un dépôt qui n'existe plus. Vos saves et vos réglages restent.

Pour recevoir ses mises à jour sur l'iPhone, ouvrez l'un de ces boutons sur
l'iPhone pour ajouter la source à votre application de signature :

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>URL de la source à copier à la main</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Si l'ancienne source de jxz4y est encore dans votre application de signature, retirez-la : elle ne répond plus, et une application de signature peut refuser une deuxième source pour la même application.
- AltStore PAL n'est pas pris en charge ; utilisez AltStore Classic ou
  SideStore.
- Sideloadly et iloader installent plutôt l'IPA de la release (sans source).

</details>

Le setup Windows, l'exe portable, l'AppImage, le `.deb` et l'appli macOS se mettent à jour eux-mêmes
depuis la proposition affichée au démarrage ou **Rechercher des mises à jour**
en bas des Paramètres.

Il vous faut une PS5 et un PC sur le même réseau local, et soit un compte
GarlicSaves, soit une PS5 jailbreakée pour l'oracle local.

> **GarlicSaves**: La file gratuite accepte jusqu’à 500 jobs de saves en
> attente, partagés entre tous. Pleine, elle ferme un moment puis rouvre toute
> seule. Les jobs prioritaires utilisent une file à part. L’appairage et les
> transferts utilisent des clés PPR : 15 sont gratuites toutes les 12 heures
> pour l’instant. La page Account de GarlicSaves montre ce qu’il reste. Le cloud
> est inclus dans l’offre mensuelle qui se renouvelle et dans les offres de 65
> jours, 4 mois et 1 an. [Priority
> Queue](https://garlicsaves.com/donate/priority).

## Démarrage rapide

La liste **Pour commencer** de la page Console vous guide dans ces étapes et
passe chacune au vert quand elle est faite :

1. Dans **Paramètres → Oracle**, cliquez sur **Autoriser cette installation**
   et validez-la avec votre compte [GarlicSaves](https://garlicsaves.com/register).
2. Sur **Console**, cliquez sur **Trouver les PlayStation**, choisissez votre
   console et appairez-la.
3. Utilisez **Téléchargement** pour copier des saves sur le PC et **Envoi**
   pour les renvoyer. Pour remplacer une save déjà présente sur la PS5,
   utilisez **Remplacer une save déjà sur ma PS5** sur la page Envoi.

**Sur Android**, touchez le **?** en haut (ou **Nouveau ? Voir comment ça
marche** sur Découvrir) : la page Aide détaille chaque étape avec des captures
annotées. Le téléchargement marche sans root ; l'envoi demande le root, et
**Accorder le root** sur la page Envoi ouvre la demande root (Magisk, KernelSU
ou APatch). Dans une VM Android, tapez l'adresse IP de la PS5 si la recherche
ne trouve rien.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

Le [guide d'utilisation](../docs/USER-GUIDE.md) couvre chaque étape, l'Account
ID et les options d'appairage, les envois, la Bibliothèque locale et le
dépannage.

<details>
<summary><b>Journal d'activité</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>File gratuite GarlicSaves en direct</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Paramètres : Priority Queue GarlicSaves</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Paramètres → Oracle : configurer une PS5 jailbreakée</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>Statistiques GarlicSaves (toutes les 5 secondes)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Paramètres : soutenir le projet</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Compiler depuis les sources

Prérequis : Rust, Node.js 22+ (22 recommandé), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Commande | Rôle |
| --- | --- |
| `npm run verify` | Tout ce qui suit, comme la CI. |
| `npm run lint` | ESLint et le contrôle des globales partagées du renderer. |
| `npm test` | Tests Node, PowerShell (s'il est installé), Python et du worker natif. |
| `npm run preview` | L'interface dans un navigateur sur http://127.0.0.1:4173/ avec des consoles et des saves simulées (`?language=fr`, `&page=settings`, `&skin=cmp` ; autre port : `npm run preview -- 4174`). Ne se connecte jamais à une PS5 et n'écrit pas `config.ini`. |
| `npm run dist` / `dist:portable` | Installateurs (voir [build/windows/build.bat](../build/windows/build.bat) pour le Python Windows embarqué). |

Sous Linux, les envois ouvrent les ports 1004–1006 via `pkexec` (PolicyKit) ;
ne lancez pas toute l'application en root.

Organisation du projet :

| Dossier | Contenu |
| --- | --- |
| `src-tauri/`, `src/` | Application de bureau ; `src/enhanced/` contient tout ce qu'ajoute GarlicTransfer Enhanced |
| `poc/` | Backend Python (protocole Data Transfer, bibliothèque, éditeur de saves) |
| `android/`, `ios/` | Ports mobiles |
| `build/` | Ressources de packaging (icônes, Linux, macOS, `build/windows/`) |
| `scripts/` | Contrôles, outils de traduction, lanceurs de tests |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Tests ; `tests/TESTING-COMMUNITY.md` est la fiche des testeurs |
| `readme/` | Ce README dans les 24 autres langues de l'application |
| `examples/` | Exemples et modèle de skin |
| `docs/` | Guide d'utilisation, architecture, format des skins, rapports |

Vos réglages, identifiants GarlicSaves, saves et journaux (`config.ini`,
`dt_downloads/`, `*.log`) sont ignorés par Git : ils ne finissent jamais dans
un commit.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) explique comment l'application
Tauri, le backend Python et les oracles s'articulent, et comment fusionner
les nouvelles versions de GarlicTransfer.

## Soutenir le projet

GarlicTransfer Enhanced est gratuit. S'il a sauvé votre progression, vous
pouvez soutenir les personnes qui le rendent possible :

| Qui | Ce qu'ils font | Soutien |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves et son hébergement | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | File de workers bénévoles | [Priority Queue](https://garlicsaves.com/donate/priority) (jobs plus rapides ; dans l'application : Paramètres → Priority Queue GarlicSaves) |

Les mêmes liens sont dans **Paramètres → Soutenir le projet**.

## Crédits

GarlicTransfer Enhanced existe grâce à GarlicTransfer et aux personnes
ci-dessous. Chaque release les cite aussi.

- [@earthonion](https://github.com/earthonion) : GarlicTransfer, GarlicSaves et le réseau de workers bénévoles
  ([Ko-fi](https://ko-fi.com/earthonion)). L'icône de l'application redessine en
  plus moderne l'ail de GarlicSaves de
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller) : les skins, la mise en page CMP, l'éditeur de
  saves et bien plus en amont, plus
  [#71](https://github.com/earthonion/GarlicTransfer/pull/71) dans Enhanced
  (Appairer / Ré-appairer / Oublier, fichiers de l'éditeur hors d'AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y) : l'application iOS ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) jusqu'à la version 0.4.30 de [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS), et le guide pour la maintenir ; elle est maintenant maintenue par [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m) : [ReRegion](https://github.com/m2k7m/re-region-web), utilisé par
  l'application iOS.
- **nobunaga_ita** (Discord) : teste le worker local sur une PS5 jailbreakée.
- [@Rival99900](https://github.com/Rival99900) : GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Contributeurs en amont : [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911), et tous ceux qui ont signalé des problèmes ou envoyé des journaux sur Discord.
- Pull requests fusionnées dans Enhanced : [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), le lecteur d'inventaire de Wilds de
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Noms des objets de Monster Hunter Wilds : [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) de [@kvasszn](https://github.com/kvasszn).
- Éditeurs de saves : Dark Souls I, II et III, Elden Ring et Nightreign de [@alfizari](https://github.com/alfizari) (Apache-2.0 et MIT), réécrits dans `src-tauri/core/src/save_editors/`.
- Données des titres PS4/PS5 : [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) de [@andshrew](https://github.com/andshrew) (MIT).

## Licence

GPL-3.0, comme GarlicTransfer. Voir [LICENSE](../LICENSE). Les données de titres
fournies gardent leur propre licence MIT
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
