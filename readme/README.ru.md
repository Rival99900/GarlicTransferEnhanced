<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Скачивайте сохранения PS5 на компьютер и загружайте их обратно, без джейлбрейка.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | **Русский** | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Перевод [английского README](../README.md); при расхождениях действует английская версия.*

GarlicTransfer Enhanced — форк [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
от earthonion. Он общается с PS5 по протоколу Data Transfer от Sony, чтобы
скачивать контейнеры сохранений на компьютер, редактировать их и отправлять
обратно на консоль с последней прошивкой. Ключи PPR приходят от
воркеров-добровольцев GarlicSaves или с вашей собственной PS5 с джейлбрейком.

> [!NOTE]
> **На PS5 должна стоять последняя прошивка.** Не используйте с этим инструментом
> DNS, блокирующий серверы Sony (то же примечание, что и для GarlicTransfer).

> [!IMPORTANT]
> Это исследовательская программа. **Сделайте резервную копию сохранений перед
> загрузкой.** Загрузка может перезаписать или удалить данные на консоли, а
> процесс сначала просит удалить исходные сохранения. Страница **Справка** в
> приложении объясняет почему.

> [!NOTE]
> GarlicTransfer Enhanced устанавливается рядом с официальным GarlicTransfer. При
> первом запуске он копирует ваши настройки GarlicTransfer, сохранённые имена
> аккаунтов и сопряжения с PS5. Сохранения попадают в
> `Documents/GarlicTransferEnhanced`; страница Библиотека предлагает скопировать
> сохранения из `Documents/GarlicTransfer` (оригиналы остаются). Один раз
> авторизуйте новую установку в **Настройки → Oracle**.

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

## Что добавляет Enhanced

По сравнению с GarlicTransfer 0.4.38. Версии Enhanced следуют нумерации
GarlicTransfer и всегда выше его последней версии, поэтому первая — **0.4.30**.

- **Для новичков**
  - Garlic Classic — оформление по умолчанию.
  - Чек-лист «С чего начать» на странице Консоль, шаги «Как это работает» на
    страницах Скачивание и Загрузка и страница **Справка** с поиском (первая
    передача, безопасность, GarlicSaves, OFW и JB, сохранения PS4, Account ID,
    частые сообщения) и формой **Сообщить о проблеме**, которая экспортирует
    отчёт об ошибке без личных данных.
  - Помощник на странице Загрузка для замены сохранения, которое уже есть на PS5
    (сохранить копию, удалить его на PS5, загрузить).
  - Понятный цветной журнал действий: каждый шаг передачи простыми словами
    (список сохранений получен, всё готово к скачиванию, сохранения отправлены,
    PS5 закрывает Data Transfer), ясная фраза для частых ошибок, строки протокола
    только с «Показать технические подробности».
  - Подтверждения в собственном окне приложения в цветах оформления вместо окон
    сообщений Windows.
  - Интерфейс на 25 языках.
- **Сохранения сохраняют дату**: сохранение, отправленное на PS5, показывает
  настоящую дату, а не 01.01.1970, а скачивание сохраняет на файле дату с PS5.
- **Внешние сохранения PS4 вместе с ключом**: **Добавить внешнее сохранение…**
  берёт сохранение и его `.bin` вместе и сам добавляет `.bin`, лежащий рядом с
  выбранным сохранением, в том числе при перетаскивании.
- **Сопряжение, которое ждёт очередь**: **Настройки → Сопряжение ждёт до** 5–30
  минут на ПК, Android и iOS; длинная очередь GarlicSaves больше его не обрывает.
- **Отправлять по одному**: каждое сохранение — отдельная передача, неудачная не
  останавливает следующие, а История группирует очередь.
- **Сравнить с Библиотекой** после Обзора (только на PS5, только на этом ПК, там
  и там) и **Скачать недостающие**; фильтры Библиотеки (PS5 / PS4, размер) и
  сортировка; звёздочка и заметка сохранения в списке Библиотеки и в Истории.
- **Режим тестировщика** в Справке для тех, кто тестирует новые версии (см.
  [памятку тестировщика](../tests/TESTING-COMMUNITY.md)); на Chromebook приложение
  объясняет, что PS5 не может достучаться до Linux-приложений, и даёт ссылку на
  приложение для Android.
- **Бесплатная очередь GarlicSaves в реальном времени**: строка на страницах
  Скачивание, Загрузка и Справка показывает, закрыта ли бесплатная очередь,
  открыта или заполнена, и когда заполненная очередь откроется снова; карточки
  становятся зелёными, когда она снова открывается. Пока она закрыта, передачи
  сразу останавливаются с понятным сообщением (участники Priority Queue
  продолжают). **Настройки → Oracle → Настроить PS5 с джейлбрейком…**
  отправляет помощника на PS5 с джейлбрейком, проверяет её ключи и службы
  сохранений, а затем переключает приложение на неё.
- **PS5 не находится?** Справка проверяет в пять шагов (та же сеть, что у PS5,
  брандмауэр, свободные порты, IPv6 link-local, VPN), каждый зелёным, оранжевым
  или красным со своим действием, а также PS5 по её адресу; в Windows
  **Исправить сеть** устраняет обычные причины (Отмена в окне брандмауэра
  Windows, общедоступная сеть, старые правила портативных версий) одним
  подтверждением администратора. Когда роутер отбрасывает поиск по всей сети,
  приложение опрашивает каждый адрес сети. См.
  [docs/network-setup.md](../docs/network-setup.md).
- **Ошибки, которые говорят, что делать**: простой заголовок и шаги на языке
  интерфейса и ответ в Справке по частым ошибкам; **Код на экране PS5?**
  объясняет код PS5, введённый в Справке, со ссылкой на
  [поиск ошибок GarlicSaves](https://garlicsaves.com/tools/error-lookup). Журнал
  действий также сохраняется на диск, один файл на запуск, а о сбое сообщается
  при следующем запуске.
- **Обновления устанавливаются сами** (установщик Windows, портативный exe для
  Windows, AppImage / .deb для Linux, macOS): приложение скачивает новую версию, проверяет её
  контрольную сумму, устанавливает и перезапускается.
- **Следит за PS5**: после каждой передачи и каждые 30 секунд в простое
  приложение проверяет, отвечает ли выбранная PS5, поэтому сопряжение снова
  работает сразу после перезапуска PS5.
- **Запускается быстрее и занимает меньше места**: с версии 0.6.0 приложение
  сделано на Tauri, Rust и TypeScript вместо Electron. Портативный exe для
  Windows уменьшился со 113 МБ до 26 МБ.
- **Больше никаких зависших загрузок**: когда сохранения отправлены, PS5,
  закрывающая Data Transfer, завершает загрузку, а не блокирует приложение с
  «another transfer is already running». Консоль, которую приложение эмулирует
  во время передачи, больше не появляется как вторая PS5.
- **Быстрее резервные копии и отправка**: **Сохранить копии всех сохранений** в
  один клик и перетаскивание файла сохранения, папки или ZIP на страницу
  Загрузка, даже до «Подготовить загрузку». Любое имя файла, которое отправляет
  PS5, сохраняется (Phasmophobia, «.txt», «.json»…), а не только несколько
  известных окончаний. Внешние сохранения принимают ID игры PS5 (PPSA) или PS4
  (CUSA) и показывают свои файлы и размер; ZIP с сохранением может хранить файлы
  в папке. Возврат на страницу Скачивание во время подготовки загрузки оставляет
  список сохранений открытым.
- **Понятный список загрузки**: сохранения сгруппированы по пользователям PS5,
  сохранения Библиотеки другого аккаунта — под именем этого аккаунта, а
  **Обновить пользователей** считывает пользователя, только что добавленного на
  PS5.
- **История** каждого скачивания и загрузки (PS5, пользователь, сохранения,
  время, причина сбоя) с кнопкой **Скачать / Отправить эти сохранения снова**.
- **Ваша PS5, ваши имена**: имя и цвет для каждой PS5 и **статус GarlicSaves**
  (задачи в вашей очереди, воркеры онлайн) на боковой панели, а в один клик —
  полная панель статистики, обновляемая каждые 5 секунд: бесплатная очередь
  (ожидающие задачи против лимита в 500, красным, когда очередь заполнена или
  закрыта) или, с Priority Queue, ваши приоритетные задачи, плюс все показатели
  GarlicSaves. Боковая панель и панель статистики показывают одну и ту же
  очередь.
- **Ошибки PS5 с пояснениями**: когда PS5 завершает передачу с ошибкой, журнал и
  окно показывают её код (например, NW-102264), что он значит и что делать.
  Загрузка сохранения, переподписанного для другого аккаунта, сначала
  спрашивает подтверждение.
- **Настройки на другой компьютер** (экспорт и импорт, никогда не ключ
  GarlicSaves и не сопряжения), любой **Account ID, добавленный вручную**,
  сочетания клавиш и журнал с поиском и фильтрами.
- **Библиотека на любом диске**: Библиотека на диске FAT32 или exFAT (флешка,
  SD-карта) работает; сохранения копируются там, где диск не умеет связывать
  файлы.
- **Исправления, отправленные в upstream**
  - «Remember PS5 pairing»: сопряжение, которое PS5 отклоняет, откладывается, и
    приложение сопрягается заново, вместо того чтобы при каждом запуске падать с
    «download backend exited with status 1»
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), в GarlicTransfer 0.4.23).
  - Загрузка больше не падает с «save manifest for entry … contains no files»,
    когда PS5 перенумеровала сохранения после вашего скачивания
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), из [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - Сборки для macOS включают собственный Python, а авторизация установки
    работает, даже когда браузер не открывается
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **Priority Queue GarlicSaves в Настройках**: смотрите, есть ли у аккаунта
  приоритет, тариф, оставшиеся дни, дату окончания и продление, а также
  оформляйте, продлевайте, управляйте или отменяйте её в окне приложения, как в
  карточке поддержки приложения для iPhone.
- **Понятные ошибки оракула ключей**: когда GarlicWorker на PS5 с джейлбрейком не
  присылает ключей («0/40 bytes»), приложение называет оракул ключей и советует
  проверить его или снова включить **Использовать удалённый оракул**; Настройки
  → Oracle сообщают, откуда берутся ключи, когда он выключен.
- **Android**: один ключ подписи для всех версий (обновления ставятся поверх
  начиная с 0.5.0), собственный ID приложения рядом с upstream, **Резервная копия
  всего** в ZIP и обратно, скачивание при выключенном экране и APK размером
  1,4 МБ.
- **Android**: шаг с кнопкой питания работает на прошивке PS5 14.40 и новее, а
  **Технические подробности** в журнале сеанса (с **Копировать журнал**)
  показывают, где останавливается передача.
- **Android для новичков**: страница **Справка** объясняет каждый шаг на
  размеченных скриншотах; на телефоне с root **Выдать root** открывает запрос
  Magisk, KernelSU или APatch, нужный для загрузки; PS5 находится даже из
  виртуальной машины Android (запомненные PS5, затем каждый адрес сети).
- **Загрузка по IPv4** на PS5 с hardware ID 3, у которой сетевой адаптер без IPv6
  ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Более стабильные задачи GarlicSaves**: загруженный или ненадолго
  недоступный сервер больше не завершает сеанс Data Transfer. Запросы
  повторяются с ограничением по времени, а HTML-страницы ошибок сокращаются до
  одной понятной строки.
- **Работает рядом с официальным приложением** с собственной папкой данных,
  установщиками и каналом обновлений; импортирует ваши настройки один раз и
  никогда не предлагает сборку upstream как «обновление».
- **Карточка поддержки в Настройках** со страницами Ko-fi людей, стоящих за
  проектом.
- **Диагностика**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) сравнивает два
  скачивания одного сохранения, теперь с текущей структурой `Saves/` +
  `Transfer-Metadata/`.
- **Нативная версия для iOS** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), альфа) и версия для Android рядом с
  настольным приложением.
- **Для разработчиков**: `npm run verify` (проверка синтаксиса, ESLint, проверка
  общих глобальных переменных рендерера, тесты Node, Python и нативного
  воркера), [руководство по архитектуре](../docs/ARCHITECTURE.md) и
  [список изменений](../CHANGELOG.md).

## Возможности

- Поиск консолей PS5 в сети или ввод IP-адреса вручную.
- Однократное сопряжение с PS5, а затем просмотр её сохранений с главного экрана.
- Скачивание одного или многих сохранений; сеанс можно держать открытым.
- Загрузка нескольких сохранений сразу выбранному пользователю.
- Локальная библиотека с поиском, импортом, экспортом и экспортом
  расшифрованного ZIP.
- Редактор сохранений: расшифровка, правка файлов, шифрование, переподписание
  для другого аккаунта, ReRegion.
- **Облачные копии** (PC, Android, iOS): участники GarlicSaves Priority Queue получают 25 ГБ для
  хранения зашифрованных сохранений онлайн, без PlayStation Plus. Файлы
  отправляются на GarlicSaves и никогда в Sony.
- **Выбор сохранений**: на странице загрузки «Выбрать сохранения…» показывает
  сохранения игры и скачивает только нужные. **Анимированные подсказки**
  показывают, что делать на PS5, а **полоса хода работы** вверху (также на
  Android и iOS) отмечает каждый шаг.
- Страница **Save Editor**: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (сохранения PS4 и PS5).
  Характеристики, все предметы с 3D-картинкой, хранилище, боссы, навыки и
  быстрые изменения: режим бога, бесконечные патроны, условия трофеев. Каждое
  изменение видно в списке, и его можно отменить до записи. На основе
  редакторов [@sekhnat](https://github.com/sekhnat),
  [@Noxde](https://github.com/Noxde), [@NotHGM](https://github.com/NotHGM) и
  [@alfizari](https://github.com/alfizari); остальные — наши, см.
  [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: машины гаража в 3D (добавление, детали, покрытие, номер) и
    внешность других персонажей. **God of War**: руны с изменяемыми
    характеристиками. **Bloodborne**: кровавые камни, Gem Forge, чаши.
  - **GTA V**: деньги, оружие, одежда, 809 машин (и из GTA Online) с краской и
    деталями, миссии, Strangers and Freaks, режиссёрский режим.
  - Сохранения из библиотеки разложены по учётным записям и слотам, с именем
    пользователя PS5.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Это изменённая версия, а не официальная: её автор не делает, не проверяет и не поддерживает её.
- Страница **Пошаговая замена**: замените сохранение PS5 сохранением
  сообщества (Save DB на GarlicSaves) или своим; сначала делается копия
  оригинала. С локальным воркером (PS5 с джейлбрейком) всё остаётся в вашей
  сети, без аккаунта GarlicSaves; к GarlicSaves обращается только поиск
  сохранений сообщества, и только по вашей просьбе.
- Оформления (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic)
  и дополнения сообщества, см. [SKINS.md](../docs/SKINS.md).
- Интерфейс на 25 языках: English, Čeština, Dansk, Deutsch, Ελληνικά, Español,
  Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk
  bokmål, Nederlands, Polski, Português (Brasil и Portugal), Română, Русский,
  Svenska, Türkçe, Українська, 简体中文 и 繁體中文.
- Названия игр PS4/PS5 без интернета благодаря
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds: список (только чтение) предметов в ящике, сумках и
  комплектах снаряжения каждого охотника при открытии `data001Slot.bin` в
  редакторе сохранений ([#73](https://github.com/earthonion/GarlicTransfer/pull/73),
  без ассистента Ollama).

## Скачать

Последнюю версию можно взять на [странице релизов](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| Система | Файл |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (установщик) или `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (без установки, запускается из любой папки; первый запуск версии один раз её распаковывает, последующие — сразу) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (для загрузки нужен root) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (альфа, ad-hoc подпись: устанавливайте через SideStore, AltStore, Sideloadly или iloader) |

Приложение iOS собирается из [`ios/`](../ios/README.md). Его начал [@jxzvyy](https://github.com/jxzvyy) (ранее jxz4y) и прекратил работу над ним в декабре 2026 года: с версии 0.6.4 оно поддерживается здесь ([руководство для сопровождающего](../ios/MAINTAINER_GUIDE.md)). Номер версии тот же, что у других приложений, а обновления оно ищет в релизах этого репозитория. Angel Garlic и Enhanced Garlic доступны как альтернативные значки.

> **У вас 0.6.3 или старше?** Один раз установите 0.6.4 поверх: приложение искало обновления в репозитории, которого больше нет. Сохранения и настройки останутся.

Чтобы получать обновления на iPhone, откройте на нём одну из этих кнопок и
добавьте источник в своё приложение для подписи:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>URL источника для ручного копирования</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Если старый источник jxz4y всё ещё есть в вашем приложении для подписи, удалите его: он больше не отвечает, а приложение для подписи может отказаться от второго источника для того же приложения.
- AltStore PAL не поддерживается; используйте AltStore Classic или SideStore.
- Sideloadly и iloader вместо этого устанавливают IPA из релиза (без источника).

</details>

Установщик Windows, портативный exe и AppImage / `.deb` / macOS обновляются сами из запроса при
запуске или через **Проверить обновления** внизу Настроек.

Нужны PS5 и компьютер в одной локальной сети, а также аккаунт GarlicSaves или
PS5 с джейлбрейком для локального оракула.

> **GarlicSaves**: В бесплатной очереди до 500 ожидающих заданий, общих для
> всех. Когда она заполнена, она ненадолго закрывается, а потом открывается
> сама. Приоритетные задания идут в отдельной очереди. Сопряжение и передача
> используют ключи PPR: пока 15 бесплатных каждые 12 часов. Остаток показан на
> странице Account сайта GarlicSaves. Облако входит в месячный тариф с
> продлением и в тарифы на 65 дней, 4 месяца и 1 год. [Priority
> Queue](https://garlicsaves.com/donate/priority).

## Быстрый старт

Чек-лист **С чего начать** на странице Консоль проведёт вас по этим шагам и
отметит зелёным каждый выполненный:

1. В **Настройки → Oracle** нажмите **Авторизовать эту установку** и
   подтвердите её своим аккаунтом [GarlicSaves](https://garlicsaves.com/register).
2. На странице **Консоль** нажмите **Найти PlayStation**, выберите консоль и
   выполните сопряжение.
3. Используйте **Скачивание**, чтобы копировать сохранения на компьютер, и
   **Загрузку**, чтобы отправлять их обратно. Чтобы заменить сохранение, которое
   уже есть на PS5, используйте **Заменить сохранение, которое уже есть на моей
   PS5** на странице Загрузка.

**На Android** нажмите **?** вверху (или **Впервые здесь? Как это работает** на
странице Обзор): страница Справка разбирает каждый шаг на размеченных
скриншотах. Скачивание работает без root; для загрузки нужен root, и **Выдать
root** на странице Загрузка открывает запрос root (Magisk, KernelSU или APatch).
В виртуальной машине Android введите IP-адрес PS5, если поиск ничего не находит.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

[Руководство пользователя](../docs/USER-GUIDE.md) описывает каждый шаг, Account ID и
параметры сопряжения, загрузку, локальную библиотеку и решение проблем.

<details>
<summary><b>Журнал действий</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>Бесплатная очередь GarlicSaves в реальном времени</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Настройки: Priority Queue GarlicSaves</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Настройки → Oracle: настройка PS5 с джейлбрейком</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>Статистика GarlicSaves (каждые 5 секунд)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Настройки: поддержать проект</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Сборка из исходников

Требования: Rust, Node.js 22+ (рекомендуется 22), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Команда | Назначение |
| --- | --- |
| `npm run verify` | Всё, что ниже, как в CI. |
| `npm run lint` | ESLint и проверка общих глобальных переменных рендерера. |
| `npm test` | Тесты Node, PowerShell (если установлен), Python и нативного воркера. |
| `npm run preview` | Интерфейс в браузере по адресу http://127.0.0.1:4173/ с имитацией консолей и сохранений (`?language=ru`, `&page=settings`, `&skin=cmp`; другой порт: `npm run preview -- 4174`). Никогда не подключается к PS5 и не записывает `config.ini`. |
| `npm run dist` / `dist:portable` | Установщики (встроенный Python для Windows см. в [build/windows/build.bat](../build/windows/build.bat)). |

В Linux загрузка открывает порты 1004–1006 через `pkexec` (PolicyKit); не
запускайте всё приложение от root.

Структура проекта:

| Папка | Содержимое |
| --- | --- |
| `src-tauri/`, `src/` | Настольное приложение; `src/enhanced/` содержит всё, что добавляет GarlicTransfer Enhanced |
| `poc/` | Бэкенд на Python (протокол Data Transfer, библиотека, редактор сохранений) |
| `android/`, `ios/` | Мобильные версии |
| `build/` | Ресурсы для сборки пакетов (значки, Linux, macOS, `build/windows/`) |
| `scripts/` | Проверки, инструменты перевода, запуск тестов |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Тесты; `tests/TESTING-COMMUNITY.md` — памятка тестировщика |
| `readme/` | Этот README на остальных 24 языках приложения |
| `examples/` | Примеры и шаблон оформлений |
| `docs/` | Руководство пользователя, архитектура, формат оформлений, отчёты |

Ваши настройки, учётные данные GarlicSaves, сохранения и журналы (`config.ini`,
`dt_downloads/`, `*.log`) игнорируются Git, поэтому никогда не попадут в коммит.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) объясняет, как связаны приложение
Tauri, бэкенд на Python и оракулы и как сливать новые версии GarlicTransfer.

## Поддержать проект

GarlicTransfer Enhanced бесплатен. Если он спас ваш прогресс, вы можете
поддержать людей, благодаря которым он существует:

| Кто | Что делает | Поддержка |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves и его хостинг | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Очередь воркеров-добровольцев | [Priority Queue](https://garlicsaves.com/donate/priority) (задачи быстрее; в приложении: Настройки → Priority Queue GarlicSaves) |

Те же ссылки есть в **Настройки → Поддержать проект**.

## Благодарности

GarlicTransfer Enhanced существует благодаря GarlicTransfer и людям ниже. Каждый
релиз тоже их перечисляет.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves и сеть воркеров-добровольцев
  ([Ko-fi](https://ko-fi.com/earthonion)). Значок приложения — обновлённая
  перерисовка чеснока GarlicSaves из
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): оформления, макет CMP, редактор сохранений и многое
  другое в upstream, а также
  [#71](https://github.com/earthonion/GarlicTransfer/pull/71) в Enhanced
  (Сопряжение / Повторное сопряжение / Забыть, файлы редактора вне AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): приложение iOS ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) до версии 0.4.30 в [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) и руководство по его поддержке; теперь его поддерживает [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m): [ReRegion](https://github.com/m2k7m/re-region-web), который использует приложение для iOS.
- **nobunaga_ita** (Discord): тестирует локальный воркер на PS5 с джейлбрейком.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Участники upstream: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911) и все, кто сообщал о проблемах или присылал журналы в Discord.
- Pull request'ы, слитые в Enhanced: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), чтение инвентаря Wilds из
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Названия предметов Monster Hunter Wilds: [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) от [@kvasszn](https://github.com/kvasszn).
- Редакторы сохранений: Dark Souls I, II и III, Elden Ring и Nightreign от [@alfizari](https://github.com/alfizari) (Apache-2.0 и MIT), переписаны в `src-tauri/core/src/save_editors/`.
- Данные об играх PS4/PS5: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) от [@andshrew](https://github.com/andshrew) (MIT).

## Лицензия

GPL-3.0, как и GarlicTransfer. См. [LICENSE](../LICENSE). Встроенные данные об играх
сохраняют собственную лицензию MIT
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
