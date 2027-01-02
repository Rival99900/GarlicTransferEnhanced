<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Завантажуйте збереження PS5 на комп'ютер і надсилайте їх назад, без джейлбрейку.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | **Українська**

</div>

*Переклад [англійського README](../README.md); у разі розбіжностей чинна англійська версія.*

GarlicTransfer Enhanced — форк [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
від earthonion. Він спілкується з PS5 через протокол Data Transfer від Sony, щоб
завантажувати контейнери збережень на комп'ютер, редагувати їх і надсилати назад
на консоль з останньою прошивкою. Ключі PPR надходять від воркерів-волонтерів
GarlicSaves або з вашої власної PS5 з джейлбрейком.

> [!NOTE]
> **На PS5 має бути остання прошивка.** Не використовуйте з цим інструментом DNS,
> що блокує сервери Sony (та сама примітка, що й для GarlicTransfer).

> [!IMPORTANT]
> Це дослідницька програма. **Зробіть резервну копію збережень перед
> надсиланням.** Надсилання може перезаписати або видалити дані на консолі, а
> процес спершу просить видалити оригінальні збереження. Сторінка **Довідка** в
> застосунку пояснює чому.

> [!NOTE]
> GarlicTransfer Enhanced встановлюється поруч з офіційним GarlicTransfer. Під час
> першого запуску він копіює ваші налаштування GarlicTransfer, збережені назви
> облікових записів і сполучення з PS5. Збереження потрапляють до
> `Documents/GarlicTransferEnhanced`; сторінка Бібліотека пропонує скопіювати
> збереження з `Documents/GarlicTransfer` (оригінали лишаються). Один раз
> авторизуйте нове встановлення в **Налаштування → Oracle**.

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

## Що додає Enhanced

Порівняно з GarlicTransfer 0.4.38. Версії Enhanced ідуть за нумерацією
GarlicTransfer і завжди вищі за його останню версію, тому перша — **0.4.30**.

- **Для початківців**
  - Garlic Classic — тема за замовчуванням.
  - Чек-лист «Перші кроки» на сторінці Консоль, кроки «Як це працює» на сторінках
    Завантаження й Надсилання та сторінка **Довідка** з пошуком (перше
    перенесення, безпека, GarlicSaves, OFW і JB, збереження PS4, Account ID,
    поширені повідомлення) і формою **Повідомити про проблему**, що експортує
    звіт про помилку без особистих даних.
  - Помічник на сторінці Надсилання для заміни збереження, яке вже є на PS5
    (зберегти копію, видалити його на PS5, надіслати).
  - Зрозумілий кольоровий журнал дій: кожен крок перенесення простими словами
    (список збережень отримано, готово до завантаження, збереження надіслано,
    PS5 закриває Data Transfer), чітке речення для поширених помилок, рядки
    протоколу лише з «Показати технічні подробиці».
  - Підтвердження у власному вікні застосунку в кольорах теми замість вікон
    повідомлень Windows.
  - Інтерфейс 25 мовами.
- **Збереження зберігають дату**: збереження, надіслане на PS5, показує справжню
  дату, а не 01.01.1970, а завантаження зберігає на файлі дату з PS5.
- **Зовнішні збереження PS4 разом із ключем**: **Додати зовнішнє збереження…**
  бере збереження та його `.bin` разом і сам додає `.bin`, що лежить поруч із
  вибраним збереженням, зокрема під час перетягування.
- **Сполучення, що чекає на чергу**: **Налаштування → Сполучення чекає до** 5–30
  хвилин на ПК, Android та iOS; довга черга GarlicSaves більше його не обриває.
- **Надсилати по одному**: кожне збереження — окреме перенесення, невдале не
  зупиняє наступні, а Історія групує чергу.
- **Порівняти з Бібліотекою** після Огляду (лише на PS5, лише на цьому ПК, і там,
  і там) і **Завантажити відсутні**; фільтри Бібліотеки (PS5 / PS4, розмір) і
  сортування; зірочка й нотатка збереження у списку Бібліотеки та в Історії.
- **Режим тестувальника** в Довідці для тих, хто тестує нові версії (див.
  [пам'ятку тестувальника](../tests/TESTING-COMMUNITY.md)); на Chromebook застосунок
  пояснює, що PS5 не може дістатися до Linux-застосунків, і дає посилання на
  застосунок для Android.
- **Безкоштовна черга GarlicSaves наживо**: рядок на сторінках Завантаження,
  Надсилання й Довідка показує, чи безкоштовна черга закрита, відкрита чи
  заповнена, і коли заповнена черга відкриється знову; картки стають зеленими,
  коли вона знову відкривається. Поки вона закрита, перенесення одразу
  зупиняються зі зрозумілим повідомленням (учасники Priority Queue
  продовжують). **Налаштування → Oracle → Налаштувати PS5 з джейлбрейком…**
  надсилає помічника на PS5 з джейлбрейком, перевіряє її ключі та служби
  збережень, а потім перемикає застосунок на неї.
- **PS5 не знаходиться?** Довідка перевіряє за п'ять кроків (та сама мережа, що й
  у PS5, брандмауер, вільні порти, IPv6 link-local, VPN), кожен зеленим,
  помаранчевим або червоним із відповідною дією, а також PS5 за її адресою; у
  Windows **Виправити мережу** усуває звичні причини (Скасувати у вікні
  брандмауера Windows, загальнодоступна мережа, старі правила портативних версій)
  одним підтвердженням адміністратора. Коли роутер відкидає пошук по всій мережі,
  застосунок опитує кожну адресу мережі. Див.
  [docs/network-setup.md](../docs/network-setup.md).
- **Помилки, що кажуть, що робити**: простий заголовок і кроки мовою інтерфейсу
  та відповідь у Довідці щодо поширених помилок; **Код на екрані PS5?** пояснює
  код PS5, введений у Довідці, з посиланням на
  [пошук помилок GarlicSaves](https://garlicsaves.com/tools/error-lookup). Журнал
  дій також зберігається на диск, один файл на запуск, а про збій повідомляється
  під час наступного запуску.
- **Оновлення встановлюються самі** (інсталятор Windows, портативний exe для
  Windows, AppImage / .deb для Linux, macOS): застосунок завантажує нову версію, перевіряє її
  контрольну суму, встановлює та перезапускається.
- **Стежить за PS5**: після кожного перенесення та кожні 30 секунд у простої
  застосунок перевіряє, чи відповідає вибрана PS5, тож сполучення знову працює
  одразу після перезапуску PS5.
- **Запускається швидше й займає менше місця**: з версії 0.6.0 застосунок
  зроблено на Tauri, Rust і TypeScript замість Electron. Портативний exe для
  Windows зменшився зі 113 МБ до 26 МБ.
- **Більше жодних завислих надсилань**: коли збереження надіслано, PS5, що
  закриває Data Transfer, завершує надсилання замість того, щоб блокувати
  застосунок повідомленням «another transfer is already running». Консоль, яку
  застосунок емулює під час перенесення, більше не з'являється як друга PS5.
- **Швидші резервні копії та надсилання**: **Резервна копія всіх збережень**
  одним клацанням і перетягування файлу збереження, теки або ZIP на сторінку
  Надсилання, навіть до «Підготувати надсилання». Будь-яка назва файлу, яку
  надсилає PS5, зберігається (Phasmophobia, «.txt», «.json»…), а не лише кілька
  відомих закінчень. Зовнішні збереження приймають ID гри PS5 (PPSA) або PS4
  (CUSA) і показують свої файли й розмір; ZIP зі збереженням може тримати файли в
  теці. Повернення на сторінку Завантаження під час підготовки надсилання
  залишає список збережень відкритим.
- **Зрозумілий список надсилання**: збереження згруповані за користувачами PS5,
  збереження Бібліотеки іншого облікового запису — під його назвою, а **Оновити
  користувачів** зчитує користувача, щойно доданого на PS5.
- **Історія** кожного завантаження й надсилання (PS5, користувач, збереження,
  час, причина збою) з кнопкою **Завантажити / Надіслати ці збереження знову**.
- **Ваша PS5, ваші назви**: назва й колір для кожної PS5 та **стан GarlicSaves**
  (завдання у вашій черзі, воркери онлайн) на бічній панелі, а за одне клацання —
  повна панель статистики, що оновлюється кожні 5 секунд: безкоштовна черга
  (завдання в очікуванні проти ліміту в 500, червоним, коли черга заповнена або
  закрита) або, з Priority Queue, ваші пріоритетні завдання, плюс усі показники
  GarlicSaves. Бічна панель і панель статистики показують ту саму чергу.
- **Помилки PS5 з поясненнями**: коли PS5 завершує перенесення з помилкою, журнал
  і вікно показують її код (наприклад, NW-102264), що він означає і що робити.
  Надсилання збереження, переписаного для іншого облікового запису, спершу
  просить підтвердження.
- **Налаштування на інший комп'ютер** (експорт та імпорт, ніколи не ключ
  GarlicSaves і не сполучення), будь-який **Account ID, доданий вручну**,
  сполучення клавіш і журнал із пошуком та фільтрами.
- **Бібліотека на будь-якому диску**: Бібліотека на диску FAT32 або exFAT
  (флешка, SD-картка) працює; збереження копіюються там, де диск не вміє
  пов'язувати файли.
- **Виправлення, надіслані в upstream**
  - «Remember PS5 pairing»: сполучення, яке PS5 відхиляє, відкладається, і
    застосунок сполучається знову, замість того щоб під час кожного запуску
    падати з «download backend exited with status 1»
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), у GarlicTransfer 0.4.23).
  - Надсилання більше не падає з «save manifest for entry … contains no files»,
    коли PS5 перенумерувала збереження після вашого завантаження
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), з [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - Збірки для macOS містять власний Python, а авторизація встановлення працює,
    навіть коли браузер не відкривається
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **Priority Queue GarlicSaves у Налаштуваннях**: дивіться, чи має обліковий
  запис пріоритет, тариф, решту днів, дату завершення та продовження, а також
  оформлюйте, продовжуйте, керуйте чи скасовуйте її у вікні застосунку, як у
  картці підтримки застосунку для iPhone.
- **Зрозумілі помилки оракула ключів**: коли GarlicWorker на PS5 з джейлбрейком не
  надсилає ключів («0/40 bytes»), застосунок називає оракул ключів і радить
  перевірити його або знову ввімкнути **Використовувати віддалений оракул**;
  Налаштування → Oracle кажуть, звідки беруться ключі, коли його вимкнено.
- **Android**: один ключ підпису для всіх версій (оновлення встановлюються поверх
  починаючи з 0.5.0), власний ID застосунку поруч з upstream, **Резервна копія
  всього** в ZIP і назад, завантаження з вимкненим екраном і APK розміром 1,4 МБ.
- **Android**: крок із кнопкою живлення працює на прошивці PS5 14.40 і новіших, а
  **Технічні подробиці** в журналі сеансу (з **Копіювати журнал**) показують, де
  зупиняється перенесення.
- **Android для початківців**: сторінка **Довідка** пояснює кожен крок на
  позначених знімках екрана; на телефоні з root **Надати root** відкриває запит
  Magisk, KernelSU або APatch, потрібний для надсилання; PS5 знаходиться навіть з
  віртуальної машини Android (запам'ятовані PS5, потім кожна адреса мережі).
- **Надсилання через IPv4** на PS5 з hardware ID 3, мережевий адаптер якої не має
  IPv6 ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Стабільніші завдання GarlicSaves**: зайнятий або ненадовго недоступний сервер
  більше не завершує сеанс Data Transfer. Запити повторюються з обмеженням часу,
  а HTML-сторінки помилок скорочуються до одного зрозумілого рядка.
- **Працює поруч з офіційним застосунком** із власною текою даних,
  інсталяторами та каналом оновлень; імпортує ваші налаштування один раз і
  ніколи не пропонує збірку upstream як «оновлення».
- **Картка підтримки в Налаштуваннях** зі сторінками Ko-fi людей, що стоять за
  проєктом.
- **Діагностика**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) порівнює два
  завантаження одного збереження, тепер із поточною структурою `Saves/` +
  `Transfer-Metadata/`.
- **Нативна версія для iOS** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), альфа) і версія для Android поруч із
  настільним застосунком.
- **Для розробників**: `npm run verify` (перевірка синтаксису, ESLint, перевірка
  спільних глобальних змінних рендерера, тести Node, Python і нативного
  воркера), [посібник з архітектури](../docs/ARCHITECTURE.md) і
  [список змін](../CHANGELOG.md).

## Можливості

- Пошук консолей PS5 у мережі або введення IP-адреси вручну.
- Одноразове сполучення з PS5, а потім перегляд її збережень з головного екрана.
- Завантаження одного чи багатьох збережень; сеанс можна тримати відкритим.
- Надсилання кількох збережень одразу вибраному користувачеві.
- Локальна бібліотека з пошуком, імпортом, експортом і експортом
  розшифрованого ZIP.
- Редактор збережень: розшифрування, редагування файлів, шифрування,
  перепідписання для іншого облікового запису, ReRegion.
- **Хмарні копії** (PC, Android, iOS): учасники GarlicSaves Priority Queue мають 25 ГБ для
  зашифрованих збережень онлайн, без PlayStation Plus. Файли надсилаються на
  GarlicSaves і ніколи до Sony.
- **Вибір збережень**: на сторінці завантаження «Вибрати збереження…» показує
  збереження гри й завантажує лише потрібні. **Анімовані підказки** показують,
  що робити на PS5, а **смуга перебігу** вгорі (також на Android та iOS)
  позначає кожен крок.
- Сторінка **Save Editor**: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (збереження PS4 і PS5).
  Характеристики, усі предмети з 3D-зображенням, сховище, боси, навички та
  швидкі зміни: режим бога, нескінченні набої, умови трофеїв. Кожна зміна є у
  списку, і її можна скасувати до запису. На основі редакторів
  [@sekhnat](https://github.com/sekhnat), [@Noxde](https://github.com/Noxde),
  [@NotHGM](https://github.com/NotHGM) і
  [@alfizari](https://github.com/alfizari); решта — наші, див.
  [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: машини гаража в 3D (додавання, деталі, покриття, номер) і
    зовнішність інших персонажів. **God of War**: руни з редагованими
    характеристиками. **Bloodborne**: криваві камені, Gem Forge, чаші.
  - **GTA V**: гроші, зброя, одяг, 809 машин (і з GTA Online) з фарбою та
    деталями, місії, Strangers and Freaks, Director Mode.
  - Збереження з бібліотеки впорядковано за обліковим записом і слотом, з
    іменем користувача PS5.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Це змінена версія, а не офіційна: її автор не робить, не перевіряє й не підтримує її.
- Сторінка **Покрокова заміна**: замініть збереження PS5 збереженням спільноти
  (Save DB на GarlicSaves) або власним; спершу робиться копія оригіналу. З
  локальним воркером (PS5 із джейлбрейком) усе залишається у вашій мережі, без
  облікового запису GarlicSaves; до GarlicSaves звертається лише пошук
  збережень спільноти, і лише на ваш запит.
- Теми (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) і
  доповнення спільноти, див. [SKINS.md](../docs/SKINS.md).
- Інтерфейс 25 мовами: English, Čeština, Dansk, Deutsch, Ελληνικά, Español,
  Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk
  bokmål, Nederlands, Polski, Português (Brasil і Portugal), Română, Русский,
  Svenska, Türkçe, Українська, 简体中文 і 繁體中文.
- Назви ігор PS4/PS5 без інтернету завдяки
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds: список (лише читання) предметів у скрині, сумках і
  комплектах спорядження кожного мисливця під час відкриття `data001Slot.bin` у
  редакторі збережень ([#73](https://github.com/earthonion/GarlicTransfer/pull/73),
  без асистента Ollama).

## Завантаження

Останню версію можна взяти на [сторінці релізів](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| Система | Файл |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (інсталятор) або `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (без встановлення, запускається з будь-якої теки; перший запуск версії один раз її розпаковує, наступні — одразу) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (для надсилання потрібен root) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (альфа, ad-hoc підпис: встановлюйте через SideStore, AltStore, Sideloadly або iloader) |

Застосунок iOS збирається з [`ios/`](../ios/README.md). Його започаткував [@jxzvyy](https://github.com/jxzvyy) (раніше jxz4y) і припинив роботу над ним у грудні 2026 року: від версії 0.6.4 він підтримується тут ([посібник супровідника](../ios/MAINTAINER_GUIDE.md)). Номер версії такий самий, як в інших застосунків, а оновлення він шукає у випусках цього репозиторію. Angel Garlic і Enhanced Garlic доступні як альтернативні значки.

> **Маєте 0.6.3 або старішу?** Один раз установіть 0.6.4 поверх: застосунок шукав оновлення в репозиторії, якого більше немає. Збереження й налаштування залишаться.

Щоб отримувати оновлення на iPhone, відкрийте на ньому одну з цих кнопок і
додайте джерело до свого застосунку для підпису:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>URL джерела для ручного копіювання</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Якщо старе джерело jxz4y ще є у вашому застосунку для підпису, видаліть його: воно більше не відповідає, а застосунок для підпису може відмовитися від другого джерела для того самого застосунку.
- AltStore PAL не підтримується; використовуйте AltStore Classic або SideStore.
- Sideloadly та iloader натомість встановлюють IPA з релізу (без джерела).

</details>

Інсталятор Windows, портативний exe і AppImage / `.deb` / macOS оновлюються самі із запиту під час
запуску або через **Перевірити оновлення** внизу Налаштувань.

Потрібні PS5 і комп'ютер в одній локальній мережі, а також обліковий запис
GarlicSaves або PS5 з джейлбрейком для локального оракула.

> **GarlicSaves**: Безкоштовна черга вміщує до 500 завдань в очікуванні,
> спільних для всіх. Коли вона заповнена, вона ненадовго закривається, а потім
> відкривається сама. Пріоритетні завдання йдуть в окремій черзі. Сполучення та
> передавання використовують ключі PPR: поки що 15 безкоштовних кожні 12 годин.
> Залишок показано на сторінці Account сайту GarlicSaves. Хмара входить до
> місячного тарифу з продовженням і до тарифів на 65 днів, 4 місяці та 1 рік.
> [Priority Queue](https://garlicsaves.com/donate/priority).

## Швидкий старт

Чек-лист **Перші кроки** на сторінці Консоль проведе вас цими кроками й позначить
зеленим кожен виконаний:

1. У **Налаштування → Oracle** натисніть **Авторизувати це встановлення** й
   підтвердьте його своїм обліковим записом
   [GarlicSaves](https://garlicsaves.com/register).
2. На сторінці **Консоль** натисніть **Знайти PlayStation**, виберіть консоль і
   виконайте сполучення.
3. Використовуйте **Завантаження**, щоб копіювати збереження на комп'ютер, і
   **Надсилання**, щоб надсилати їх назад. Щоб замінити збереження, яке вже є на
   PS5, скористайтеся **Замінити збереження, яке вже є на моїй PS5** на сторінці
   Надсилання.

**На Android** натисніть **?** угорі (або **Уперше тут? Як це працює** на сторінці
Огляд): сторінка Довідка розбирає кожен крок на позначених знімках екрана.
Завантаження працює без root; для надсилання потрібен root, і **Надати root** на
сторінці Надсилання відкриває запит root (Magisk, KernelSU або APatch). У
віртуальній машині Android введіть IP-адресу PS5, якщо пошук нічого не знаходить.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

[Посібник користувача](../docs/USER-GUIDE.md) описує кожен крок, Account ID і
параметри сполучення, надсилання, локальну бібліотеку та розв'язання проблем.

<details>
<summary><b>Журнал дій</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>Безкоштовна черга GarlicSaves наживо</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Налаштування: Priority Queue GarlicSaves</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Налаштування → Oracle: налаштування PS5 з джейлбрейком</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>Статистика GarlicSaves (кожні 5 секунд)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Налаштування: підтримати проєкт</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Збирання з вихідного коду

Вимоги: Rust, Node.js 22+ (рекомендовано 22), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Команда | Призначення |
| --- | --- |
| `npm run verify` | Усе, що нижче, як у CI. |
| `npm run lint` | ESLint і перевірка спільних глобальних змінних рендерера. |
| `npm test` | Тести Node, PowerShell (якщо встановлено), Python і нативного воркера. |
| `npm run preview` | Інтерфейс у браузері за адресою http://127.0.0.1:4173/ з імітацією консолей і збережень (`?language=uk`, `&page=settings`, `&skin=cmp`; інший порт: `npm run preview -- 4174`). Ніколи не підключається до PS5 і не записує `config.ini`. |
| `npm run dist` / `dist:portable` | Інсталятори (вбудований Python для Windows див. у [build/windows/build.bat](../build/windows/build.bat)). |

У Linux надсилання відкриває порти 1004–1006 через `pkexec` (PolicyKit); не
запускайте весь застосунок від root.

Структура проєкту:

| Тека | Вміст |
| --- | --- |
| `src-tauri/`, `src/` | Настільний застосунок; `src/enhanced/` містить усе, що додає GarlicTransfer Enhanced |
| `poc/` | Бекенд на Python (протокол Data Transfer, бібліотека, редактор збережень) |
| `android/`, `ios/` | Мобільні версії |
| `build/` | Ресурси для пакування (значки, Linux, macOS, `build/windows/`) |
| `scripts/` | Перевірки, інструменти перекладу, запуск тестів |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Тести; `tests/TESTING-COMMUNITY.md` — пам'ятка тестувальника |
| `readme/` | Цей README іншими 24 мовами застосунку |
| `examples/` | Приклади та шаблон тем |
| `docs/` | Посібник користувача, архітектура, формат тем, звіти |

Ваші налаштування, облікові дані GarlicSaves, збереження та журнали
(`config.ini`, `dt_downloads/`, `*.log`) Git ігнорує, тож вони ніколи не
потраплять у коміт.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) пояснює, як пов'язані застосунок
Tauri, бекенд на Python і оракули та як зливати нові версії GarlicTransfer.

## Підтримати проєкт

GarlicTransfer Enhanced безкоштовний. Якщо він урятував ваш прогрес, ви можете
підтримати людей, завдяки яким він існує:

| Хто | Що робить | Підтримка |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves та його хостинг | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Черга воркерів-волонтерів | [Priority Queue](https://garlicsaves.com/donate/priority) (швидші завдання; у застосунку: Налаштування → Priority Queue GarlicSaves) |

Ті самі посилання є в **Налаштування → Підтримати проєкт**.

## Подяки

GarlicTransfer Enhanced існує завдяки GarlicTransfer і людям нижче. Кожен реліз
теж їх перелічує.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves і мережа воркерів-волонтерів
  ([Ko-fi](https://ko-fi.com/earthonion)). Значок застосунку — оновлена
  перемальовка часнику GarlicSaves з
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): теми, макет CMP, редактор збережень і багато іншого
  в upstream, а також
  [#71](https://github.com/earthonion/GarlicTransfer/pull/71) в Enhanced
  (Сполучити / Сполучити знову / Забути, файли редактора поза AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): застосунок iOS ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) до версії 0.4.30 у [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) і посібник з його підтримки; тепер його підтримує [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m): [ReRegion](https://github.com/m2k7m/re-region-web), який використовує застосунок для iOS.
- **nobunaga_ita** (Discord): тестує локальний воркер на PS5 з джейлбрейком.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Учасники upstream: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911) і всі, хто повідомляв про проблеми чи надсилав журнали в Discord.
- Pull request'и, злиті в Enhanced: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), читання інвентарю Wilds з
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Назви предметів Monster Hunter Wilds: [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) від [@kvasszn](https://github.com/kvasszn).
- Редактори збережень: Dark Souls I, II і III, Elden Ring і Nightreign від [@alfizari](https://github.com/alfizari) (Apache-2.0 і MIT), переписані в `src-tauri/core/src/save_editors/`.
- Дані про ігри PS4/PS5: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) від [@andshrew](https://github.com/andshrew) (MIT).

## Ліцензія

GPL-3.0, як і GarlicTransfer. Див. [LICENSE](../LICENSE). Вбудовані дані про ігри
зберігають власну ліцензію MIT
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
