<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Descarga las partidas guardadas de tu PS5 en tu PC y vuelve a subirlas, sin jailbreak.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | **Español** | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Traducción del [README en inglés](../README.md); si hay diferencias, vale la versión inglesa.*

GarlicTransfer Enhanced es un fork de [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
de earthonion. Se comunica con la PS5 mediante el protocolo Data Transfer de
Sony para descargar contenedores de partidas guardadas a un PC, editarlos y
enviarlos de vuelta a una consola con el firmware más reciente. Las claves PPR
vienen de los workers voluntarios de GarlicSaves o de tu propia PS5 con
jailbreak.

> [!NOTE]
> **La PS5 debe tener el firmware más reciente.** No uses con esta herramienta un
> DNS que bloquee los servidores de Sony (la misma advertencia que en
> GarlicTransfer).

> [!IMPORTANT]
> Es software de investigación. **Haz una copia de tus partidas antes de
> subirlas.** Una subida puede sobrescribir o borrar datos de la consola, y el
> proceso te pide borrar antes las partidas originales. La página **Ayuda** de la
> aplicación explica por qué.

> [!NOTE]
> GarlicTransfer Enhanced se instala junto al GarlicTransfer oficial. En su primer
> inicio copia tus ajustes de GarlicTransfer, los nombres de cuentas guardados y
> los emparejamientos de PS5. Las partidas van a
> `Documents/GarlicTransferEnhanced`; la página Biblioteca ofrece copiar las de
> `Documents/GarlicTransfer` (se conservan los originales). Autoriza la nueva
> instalación una vez en **Ajustes → Oracle**.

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

## Lo que añade Enhanced

Comparado con GarlicTransfer 0.4.38. Las versiones de Enhanced siguen la
numeración de GarlicTransfer y quedan por encima de su última versión, así que la
primera es la **0.4.30**.

- **Pensado para principiantes**
  - Garlic Classic es el skin por defecto.
  - Una lista «Primeros pasos» en la página Consola, pasos «Cómo funciona» en
    Descargar y Subir, y una página **Ayuda** con buscador (primera
    transferencia, seguridad, GarlicSaves, OFW y JB, partidas de PS4, Account
    ID, mensajes habituales) y un formulario **Informar de un problema** que
    exporta un informe de error sin datos personales.
  - Un asistente en la página Subir para reemplazar una partida que ya está en
    la PS5 (guardar una copia, borrarla en la PS5, subirla).
  - Un registro de actividad legible y en color: cada paso de la transferencia
    en palabras sencillas (lista de partidas recibida, listo para descargar,
    partidas enviadas, la PS5 cierra Data Transfer), una frase clara para los
    errores habituales y las líneas del protocolo solo con «Mostrar detalles
    técnicos».
  - Confirmaciones en un diálogo propio de la aplicación, con los colores del
    skin, en lugar de los cuadros de mensaje de Windows.
  - La interfaz en 25 idiomas.
- **Las partidas conservan su fecha**: una partida enviada a la PS5 muestra su
  fecha real, ya no el 1/1/1970, y una descarga conserva en el archivo la fecha
  de la PS5.
- **Partidas externas de PS4 con su clave**: **Añadir partida externa…** toma la
  partida y su `.bin` a la vez, y añade sola el `.bin` que está junto a la
  partida elegida, también al arrastrarla.
- **Un emparejamiento que espera a la cola**: **Ajustes → El emparejamiento
  espera hasta** 5 a 30 minutos, en PC, Android e iOS; una cola larga de
  GarlicSaves ya no lo interrumpe.
- **Enviar una por una**: cada partida es una transferencia aparte, un fallo no
  detiene las siguientes y el Historial agrupa la cola.
- **Comparar con la Biblioteca** después de Explorar (solo en la PS5, solo en
  este PC, en ambos) con **Descargar lo que falta**; filtros de la Biblioteca
  (PS5 / PS4, tamaño) y orden; la estrella y la nota de una partida en la lista
  de la Biblioteca y en el Historial.
- **Modo probador** en Ayuda para quienes prueban versiones nuevas (consulta la
  [hoja del probador](../tests/TESTING-COMMUNITY.md)); en un Chromebook, la
  aplicación explica que la PS5 no puede llegar a las aplicaciones Linux y
  enlaza la aplicación Android.
- **Cola gratuita de GarlicSaves en directo**: una línea en Descargar, Subir y
  Ayuda indica si la cola gratuita está cerrada, abierta o llena, y cuándo
  vuelve a abrir una cola llena; las tarjetas se ponen verdes cuando reabre.
  Mientras está cerrada, las transferencias se detienen enseguida con un
  mensaje claro (los miembros de la Priority Queue siguen). **Ajustes → Oracle
  → Configurar una PS5 con jailbreak…** envía el helper a una PS5 con
  jailbreak, prueba sus claves y servicios de partidas y luego cambia la
  aplicación a ella.
- **¿No se encuentra la PS5?** Ayuda comprueba en cinco pasos (misma red que la
  PS5, cortafuegos, puertos libres, IPv6 link-local, VPN), cada uno en verde,
  naranja o rojo con su acción, y la PS5 en su dirección; en Windows,
  **Reparar la red** corrige las causas habituales (un Cancelar en la ventana
  del cortafuegos de Windows, una red pública, reglas antiguas de versiones
  portables) con una sola aprobación de administrador. Cuando el router
  descarta las búsquedas en toda la red, la aplicación pregunta a cada
  dirección. Consulta [docs/network-setup.md](../docs/network-setup.md).
- **Errores que dicen qué hacer**: un título sencillo y los pasos, en el idioma
  de la interfaz, y una respuesta de Ayuda para los errores habituales; **¿Un
  código en la pantalla de la PS5?** explica un código de PS5 escrito en Ayuda,
  con un enlace a la
  [búsqueda de errores de GarlicSaves](https://garlicsaves.com/tools/error-lookup).
  El registro de actividad también se guarda en disco, un archivo por inicio, y
  un cierre inesperado se avisa en el siguiente inicio.
- **Las actualizaciones se instalan solas** (instalador de Windows, exe
  portable de Windows, AppImage / .deb de Linux, macOS): la aplicación descarga la nueva
  versión, comprueba su suma de verificación, la instala y se reinicia.
- **Sigue a la PS5**: después de cada transferencia y cada 30 segundos en
  reposo, la aplicación comprueba que la PS5 elegida sigue respondiendo, así el
  emparejamiento vuelve a funcionar justo después de reiniciar la PS5.
- **Arranca más rápido y ocupa menos**: desde la 0.6.0 la aplicación está
  hecha con Tauri, Rust y TypeScript en lugar de Electron. El exe portable de
  Windows pasó de 113 MB a 26 MB.
- **Se acabaron las subidas bloqueadas**: una vez enviadas las partidas, una PS5
  que cierra Data Transfer termina la subida en lugar de bloquear la aplicación
  con «another transfer is already running». La consola que la aplicación
  emula durante una transferencia ya no aparece como una segunda PS5.
- **Copias y envíos más rápidos**: **Copiar todas las partidas** en un clic, y
  arrastra un archivo de partida, una carpeta o un ZIP a la página Subir, incluso
  antes de Preparar la subida. Se conserva cualquier nombre de archivo que envíe
  la PS5 (Phasmophobia, «.txt», «.json»…), no solo unos pocos sufijos
  conocidos. Las partidas externas aceptan un ID de juego de PS5 (PPSA) o de PS4
  (CUSA) y muestran sus archivos y su tamaño; un ZIP puede guardar sus archivos
  en una carpeta. Volver a Descargar mientras se prepara una subida mantiene
  abierta la lista de partidas.
- **Una lista de subida con sentido**: partidas agrupadas por usuario de la
  PS5, las partidas de la Biblioteca de otra cuenta bajo el nombre de esa cuenta,
  y **Actualizar usuarios** para leer un usuario recién añadido a la PS5.
- **Historial** de cada descarga y subida (PS5, usuario, partidas, hora, motivo
  de un fallo) con **Descargar / Enviar de nuevo estas partidas**.
- **Tu PS5, tus nombres**: un nombre y un color para cada PS5, y el **estado de
  GarlicSaves** (trabajos en espera en tu cola, workers en línea) en la barra
  lateral, con un panel de estadísticas completo a un clic, actualizado cada 5
  segundos: la cola gratuita (trabajos en espera frente a su límite de 500, en
  rojo cuando está llena o cerrada) o, con la Priority Queue, tus trabajos
  prioritarios, además de todas las cifras de GarlicSaves. La barra lateral y el
  panel muestran la misma cola.
- **Errores de la PS5 explicados**: cuando la PS5 termina una transferencia con
  un error, el registro y una ventana muestran su código (como NW-102264), qué
  significa y qué hacer. Subir una partida re-firmada para otra cuenta pide
  confirmación antes.
- **Ajustes a otro PC** (exportar e importar, nunca la clave de GarlicSaves ni
  los emparejamientos), cualquier **Account ID añadido a mano**, atajos de
  teclado y un registro con búsqueda y filtros.
- **Biblioteca en cualquier disco**: una Biblioteca en un disco FAT32 o exFAT
  (memoria USB, tarjeta SD) funciona; las partidas se copian donde el disco no
  puede enlazar archivos.
- **Correcciones enviadas a upstream**
  - «Remember PS5 pairing»: un emparejamiento que la PS5 rechaza se deja de lado
    y la aplicación vuelve a emparejar, en lugar de fallar en cada inicio con
    «download backend exited with status 1»
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), en GarlicTransfer 0.4.23).
  - La subida ya no falla con «save manifest for entry … contains no files»
    cuando la PS5 renumeró sus partidas después de tu descarga
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), de [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - Las versiones para macOS incluyen su propio Python, y autorizar una
    instalación funciona aunque el navegador no se abra
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **Priority Queue de GarlicSaves en Ajustes**: comprueba si tu cuenta tiene
  prioridad, el plan, los días que quedan, la fecha de fin y la renovación, y
  contrátala, renuévala, gestiónala o cancélala en una ventana de la
  aplicación, como la tarjeta de apoyo de la app de iPhone.
- **Errores claros del oráculo de claves**: cuando GarlicWorker en una PS5 con
  jailbreak no envía claves («0/40 bytes»), la aplicación nombra el oráculo de
  claves y aconseja revisarlo o volver a activar **Usar el oráculo remoto**;
  Ajustes → Oracle indica de dónde vienen las claves cuando está desactivado.
- **Android**: una sola clave de firma para todas las versiones (las
  actualizaciones se instalan encima desde la 0.5.0), su propio ID de aplicación
  junto al de upstream, **Copiar todo** a un ZIP y de vuelta, descargas que
  siguen con la pantalla apagada y un APK de 1,4 MB.
- **Android**: el paso del botón de encendido funciona con el firmware de PS5
  14.40 y posteriores, y los **Detalles técnicos** del registro de sesión (con
  **Copiar registro**) muestran dónde se detiene una transferencia.
- **Android para principiantes**: una página **Ayuda** explica cada paso con
  capturas señaladas; en un teléfono rooteado, **Conceder root** abre la
  petición de Magisk, KernelSU o APatch que necesita la subida; las PS5 se
  encuentran incluso desde una máquina virtual Android (PS5 recordadas y luego
  cada dirección de la red).
- **Subida por IPv4** a una PS5 con hardware ID 3 cuyo adaptador de red no tiene
  IPv6 ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Trabajos de GarlicSaves más estables**: un servidor ocupado o
  momentáneamente inaccesible ya no termina la sesión de Data Transfer. Las
  peticiones se reintentan con límite de tiempo y las páginas de error HTML se
  reducen a una línea legible.
- **Funciona junto a la aplicación oficial** con su propia carpeta de datos,
  instaladores y canal de actualizaciones; importa tus ajustes una vez y nunca
  ofrece una versión de upstream como «actualización».
- **Tarjeta de apoyo en Ajustes** con las páginas de Ko-fi de las personas detrás
  del proyecto.
- **Diagnóstico**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) compara dos descargas de
  la misma partida, ahora con la estructura actual `Saves/` +
  `Transfer-Metadata/`.
- **Port nativo para iOS** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alfa) y el port de Android, junto a la
  aplicación de escritorio.
- **Para desarrolladores**: `npm run verify` (comprobación de sintaxis, ESLint,
  comprobación de los globales compartidos del renderer, pruebas de Node, Python
  y del worker nativo), una [guía de arquitectura](../docs/ARCHITECTURE.md) y un
  [registro de cambios](../CHANGELOG.md).

## Funciones

- Encontrar consolas PS5 en tu red o escribir una dirección IP a mano.
- Emparejar una PS5 una vez y explorar sus partidas desde la pantalla de
  inicio.
- Descargar una o varias partidas; mantener la sesión abierta para seguir.
- Subir varias partidas a la vez al usuario que elijas.
- Biblioteca local con búsqueda, importación, exportación y exportación ZIP
  descifrada.
- Editor de partidas: descifrar, editar archivos, cifrar, re-firmar para otra
  cuenta, ReRegion.
- **Copias en la nube** (PC, Android, iOS): los miembros de la Priority Queue de GarlicSaves
  tienen 25 GB para guardar en línea sus partidas cifradas, sin PlayStation
  Plus. Los archivos van a GarlicSaves, nunca a Sony.
- **Elegir partidas**: en la página Descarga, «Elegir partidas…» muestra las
  partidas de un juego y descarga solo las que quieres. Unas **guías animadas**
  muestran qué hacer en la PS5, y la **barra de progreso** de arriba (también en
  Android e iOS) sigue cada paso.
- Página **Save Editor**: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (guardados de PS4 y PS5).
  Atributos, todos los objetos con una imagen 3D, baúl, jefes, habilidades y
  cambios rápidos: modo dios, munición infinita, lo que pide un trofeo. Cada
  cambio aparece en una lista y se puede deshacer antes de escribir. A partir
  de los editores de [@sekhnat](https://github.com/sekhnat),
  [@Noxde](https://github.com/Noxde), [@NotHGM](https://github.com/NotHGM) y
  [@alfizari](https://github.com/alfizari); los demás son nuestros, ver
  [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: los coches del garaje en 3D (añadir, piezas, acabado,
    matrícula) y el aspecto de otros personajes. **God of War**: runas con
    estadísticas editables. **Bloodborne**: gemas de sangre, Gem Forge,
    cálices.
  - **GTA V**: dinero, armas, ropa, 809 vehículos (también los de GTA Online)
    con pintura y piezas, misiones, Extraños y locos, modo Director.
  - Las partidas de la Biblioteca se muestran por cuenta y por ranura, con el
    nombre del usuario de PS5.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Esta es una versión modificada, no la oficial: su autor no la hace, ni la revisa, ni le da soporte.
- Página **Guardado guiado**: reemplaza un guardado de la PS5 por uno de la
  comunidad (Save DB de GarlicSaves) o por el tuyo, con una copia previa del
  original. Con un worker local (una PS5 con jailbreak) todo se queda en tu
  red, sin cuenta de GarlicSaves; solo la búsqueda de guardados de la
  comunidad contacta con GarlicSaves, y solo cuando la pides.
- Skins (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) y
  complementos de la comunidad, consulta [SKINS.md](../docs/SKINS.md).
- Interfaz en 25 idiomas: English, Čeština, Dansk, Deutsch, Ελληνικά, Español,
  Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk
  bokmål, Nederlands, Polski, Português (Brasil y Portugal), Română, Русский,
  Svenska, Türkçe, Українська, 简体中文 y 繁體中文.
- Nombres de juegos de PS4/PS5 sin conexión gracias a
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds: una lista de solo lectura de los objetos del cofre, las
  bolsas y los equipamientos de cada cazador, al abrir `data001Slot.bin` en el
  editor de partidas ([#73](https://github.com/earthonion/GarlicTransfer/pull/73),
  sin el asistente Ollama).

## Descarga

Consigue la última versión en la [página de releases](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| Sistema | Archivo |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (instalador) o `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (sin instalación, ejecútalo desde cualquier carpeta; el primer inicio de una versión la descomprime una vez, los siguientes son inmediatos) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (subir requiere root) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alfa, firmado ad hoc: instálalo con SideStore, AltStore, Sideloadly o iloader) |

La app de iOS se compila desde [`ios/`](../ios/README.md). [@jxzvyy](https://github.com/jxzvyy) (antes jxz4y) la empezó y dejó de trabajar en ella en diciembre de 2026: se mantiene aquí desde la versión 0.6.4 ([guía de mantenimiento](../ios/MAINTAINER_GUIDE.md)). Tiene el mismo número de versión que las demás apps y busca sus actualizaciones en las versiones de este repositorio. Angel Garlic y Enhanced Garlic están disponibles como iconos alternativos.

> **¿Vienes de la 0.6.3 o anterior?** Instala la 0.6.4 encima una vez: la app buscaba sus actualizaciones en un repositorio que ya no existe. Tus partidas y ajustes se conservan.

Para recibir sus actualizaciones en el iPhone, abre uno de estos botones en el
iPhone para añadir la fuente a tu aplicación de firma:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>URL de la fuente para copiar a mano</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Si la antigua fuente de jxz4y sigue en tu app de firma, quítala: ya no responde, y una app de firma puede rechazar una segunda fuente para la misma app.
- AltStore PAL no es compatible; usa AltStore Classic o SideStore.
- Sideloadly e iloader instalan en su lugar el IPA de la release (sin fuente).

</details>

El instalador de Windows, el exe portable y el AppImage / `.deb` / macOS se actualizan solos
desde el aviso que aparece al iniciar o desde **Buscar actualizaciones** al final
de Ajustes.

Necesitas una PS5 y un PC en la misma red local, y una cuenta de GarlicSaves o
una PS5 con jailbreak para el oráculo local.

> **GarlicSaves**: La cola gratuita admite hasta 500 trabajos en espera,
> compartidos entre todos. Cuando se llena, cierra un rato y vuelve a abrir
> sola. Los trabajos prioritarios usan una cola aparte. La vinculación y las
> transferencias usan claves PPR: por ahora, 15 son gratis cada 12 horas. La
> página Account de GarlicSaves muestra lo que queda. La nube va incluida en el
> plan mensual que se renueva y en los planes de 65 días, 4 meses y 1 año.
> [Priority Queue](https://garlicsaves.com/donate/priority).

## Inicio rápido

La lista **Primeros pasos** de la página Consola te guía por estos pasos y pone
cada uno en verde cuando está hecho:

1. En **Ajustes → Oracle**, haz clic en **Autorizar esta instalación** y
   apruébala con tu cuenta de [GarlicSaves](https://garlicsaves.com/register).
2. En **Consola**, haz clic en **Buscar PlayStation**, elige tu consola y
   emparéjala.
3. Usa **Descargar** para copiar partidas al PC y **Subir** para enviarlas de
   vuelta. Para reemplazar una partida que ya está en la PS5, usa **Reemplazar
   una partida que ya está en mi PS5** en la página Subir.

**En Android**, toca el **?** de arriba (o **¿Eres nuevo? Mira cómo funciona**
en Descubrir): la página Ayuda explica cada paso con capturas señaladas.
Descargar funciona sin root; subir necesita root, y **Conceder root** en la
página Subir abre la petición de root (Magisk, KernelSU o APatch). En una
máquina virtual Android, escribe la dirección IP de la PS5 si la búsqueda no
encuentra nada.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

La [guía de usuario](../docs/USER-GUIDE.md) cubre cada paso, el Account ID y las
opciones de emparejamiento, las subidas, la biblioteca local y la solución de
problemas.

<details>
<summary><b>Registro de actividad</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>Cola gratuita de GarlicSaves en directo</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Ajustes: Priority Queue de GarlicSaves</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Ajustes → Oracle: configurar una PS5 con jailbreak</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>Estadísticas de GarlicSaves (cada 5 segundos)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Ajustes: apoyar el proyecto</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Compilar desde el código fuente

Requisitos: Rust, Node.js 22+ (22 recomendado), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Comando | Para qué sirve |
| --- | --- |
| `npm run verify` | Todo lo siguiente, como en la CI. |
| `npm run lint` | ESLint y la comprobación de globales compartidos del renderer. |
| `npm test` | Pruebas de Node, PowerShell (si está instalado), Python y del worker nativo. |
| `npm run preview` | La interfaz en un navegador en http://127.0.0.1:4173/ con consolas y partidas simuladas (`?language=es`, `&page=settings`, `&skin=cmp`; otro puerto: `npm run preview -- 4174`). Nunca se conecta a una PS5 ni escribe `config.ini`. |
| `npm run dist` / `dist:portable` | Instaladores (consulta [build/windows/build.bat](../build/windows/build.bat) para el Python de Windows incluido). |

En Linux, las subidas abren los puertos 1004–1006 mediante `pkexec` (PolicyKit);
no ejecutes toda la aplicación como root.

Estructura del proyecto:

| Carpeta | Contenido |
| --- | --- |
| `src-tauri/`, `src/` | Aplicación de escritorio; `src/enhanced/` contiene todo lo que añade GarlicTransfer Enhanced |
| `poc/` | Backend en Python (protocolo Data Transfer, biblioteca, editor de partidas) |
| `android/`, `ios/` | Ports móviles |
| `build/` | Recursos de empaquetado (iconos, Linux, macOS, `build/windows/`) |
| `scripts/` | Comprobaciones, herramientas de traducción, lanzadores de pruebas |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Pruebas; `tests/TESTING-COMMUNITY.md` es la hoja para probadores |
| `readme/` | Este README en los otros 24 idiomas de la aplicación |
| `examples/` | Ejemplos y plantilla de skins |
| `docs/` | Guía de usuario, arquitectura, formato de skins, informes |

Tus ajustes, credenciales de GarlicSaves, partidas y registros (`config.ini`,
`dt_downloads/`, `*.log`) los ignora Git, así que nunca acaban en un commit.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) explica cómo encajan la aplicación
Tauri, el backend en Python y los oráculos, y cómo fusionar nuevas versiones
de GarlicTransfer.

## Apoya el proyecto

GarlicTransfer Enhanced es gratuito. Si salvó tu progreso, puedes apoyar a las
personas que lo hacen posible:

| Quién | Qué hace | Apoyo |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves y su alojamiento | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Cola de workers voluntarios | [Priority Queue](https://garlicsaves.com/donate/priority) (trabajos más rápidos; en la aplicación: Ajustes → Priority Queue de GarlicSaves) |

Los mismos enlaces están en **Ajustes → Apoyar el proyecto**.

## Créditos

GarlicTransfer Enhanced existe gracias a GarlicTransfer y a las personas de
abajo. Cada release también las nombra.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves y la red de workers voluntarios
  ([Ko-fi](https://ko-fi.com/earthonion)). El icono de la aplicación es una
  versión modernizada del ajo de GarlicSaves de
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): skins, el diseño CMP, el editor de partidas y mucho
  más en upstream, además de
  [#71](https://github.com/earthonion/GarlicTransfer/pull/71) en Enhanced
  (Emparejar / Volver a emparejar / Olvidar, archivos del editor fuera de
  AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): la app de iOS ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) hasta la versión 0.4.30 de [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) y la guía para mantenerla; ahora la mantiene [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m): [ReRegion](https://github.com/m2k7m/re-region-web), que usa la aplicación iOS.
- **nobunaga_ita** (Discord): prueba el worker local en una PS5 con jailbreak.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Colaboradores de upstream: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911) y todos los que informaron de problemas o enviaron registros en Discord.
- Pull requests fusionadas en Enhanced: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), el lector del inventario de Wilds de
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Nombres de objetos de Monster Hunter Wilds: [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) de [@kvasszn](https://github.com/kvasszn).
- Editores de partidas: Dark Souls I, II y III, Elden Ring y Nightreign de [@alfizari](https://github.com/alfizari) (Apache-2.0 y MIT), reescritos en `src-tauri/core/src/save_editors/`.
- Datos de títulos de PS4/PS5: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) de [@andshrew](https://github.com/andshrew) (MIT).

## Licencia

GPL-3.0, como GarlicTransfer. Consulta [LICENSE](../LICENSE). Los datos de títulos
incluidos conservan su propia licencia MIT
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
