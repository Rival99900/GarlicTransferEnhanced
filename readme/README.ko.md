<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**탈옥 없이 PS5 세이브를 PC로 내려받고 다시 PS5로 올리세요.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | **한국어** | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | [Português (Brasil)](README.pt-BR.md) | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*[영어 README](../README.md)의 번역입니다. 내용이 다르면 영어판이 우선합니다.*

GarlicTransfer Enhanced는 earthonion의 [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)를
포크한 프로젝트입니다. Sony의 데이터 전송(Data Transfer) 프로토콜로 PS5와 통신해
세이브 컨테이너를 PC로 내려받고, 편집한 뒤, 최신 펌웨어의 콘솔로 다시 보냅니다.
PPR 키는 GarlicSaves 자원봉사 워커나 직접 가진 탈옥 PS5에서 받아옵니다.

> [!NOTE]
> **PS5는 최신 펌웨어여야 합니다.** 이 도구를 쓸 때는 Sony 서버를 차단하는 DNS를
> 사용하지 마세요(GarlicTransfer와 같은 안내입니다).

> [!IMPORTANT]
> 연구용 소프트웨어입니다. **업로드 전에 세이브를 백업하세요.** 업로드는 콘솔의
> 세이브 데이터를 덮어쓰거나 지울 수 있고, 절차상 원래 세이브를 먼저 삭제하라고
> 요청합니다. 그 이유는 앱의 **도움말** 페이지에서 설명합니다.

> [!NOTE]
> GarlicTransfer Enhanced는 공식 GarlicTransfer와 나란히 설치됩니다. 처음 실행할 때
> GarlicTransfer 설정, 저장된 계정 이름, PS5 페어링을 복사합니다. 세이브는
> `Documents/GarlicTransferEnhanced`에 저장되며, 라이브러리 페이지에서
> `Documents/GarlicTransfer`의 세이브를 복사할 수 있습니다(원본은 그대로 둡니다).
> 새 설치는 **설정 → Oracle**에서 한 번 인증하세요.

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

## Enhanced가 더한 것

GarlicTransfer 0.4.38과 비교한 내용입니다. Enhanced 버전은 GarlicTransfer의 번호를
따르면서 그 최신 버전보다 높게 유지되므로, 첫 버전은 **0.4.30**입니다.

- **초보자를 위한 설계**
  - 기본 스킨은 Garlic Classic입니다.
  - 콘솔 페이지의 "시작하기" 체크리스트, 다운로드와 업로드의 "작동 방식" 단계,
    검색이 되는 **도움말** 페이지(첫 전송, 안전, GarlicSaves, OFW와 JB, PS4 세이브,
    계정 ID, 자주 보는 메시지), 개인 정보 없이 버그 보고서를 내보내는
    **문제 신고** 양식.
  - 업로드 페이지에서 PS5에 이미 있는 세이브를 교체하도록 돕는 도우미(사본 보관,
    PS5에서 삭제, 업로드).
  - 읽기 쉬운 컬러 활동 로그: 전송 단계마다 쉬운 말로 표시(세이브 목록 수신,
    다운로드 준비 완료, 세이브 전송 완료, PS5가 데이터 전송 종료), 흔한 오류에는
    명확한 한 문장, 프로토콜 줄은 "기술 세부 정보 표시"에서만.
  - Windows 메시지 상자 대신 스킨 색상에 맞춘 앱 자체 확인 대화상자.
  - 25개 언어 인터페이스.
- **세이브 날짜 유지**: PS5로 보낸 세이브가 1970/1/1이 아니라 실제 날짜를 보여
  주고, 다운로드한 파일에도 PS5의 날짜가 남습니다.
- **키와 함께 추가하는 PS4 외부 세이브**: **외부 세이브 추가…**가 세이브와 그
  `.bin`을 함께 받고, 고른 세이브 옆의 `.bin`을 알아서 추가합니다. 끌어다 놓을
  때도 마찬가지입니다.
- **대기열을 기다리는 페어링**: **설정 → 페어링 최대 대기 시간**을 5~30분으로
  정할 수 있습니다(PC, Android, iOS). GarlicSaves 대기열이 길어도 더 이상 페어링이
  끊기지 않습니다.
- **하나씩 보내기**: 세이브마다 별도로 전송하고, 하나가 실패해도 다음 세이브는
  멈추지 않으며, 기록에서 대기열을 묶어 보여 줍니다.
- 탐색 후 **라이브러리와 비교**(PS5에만, 이 PC에만, 양쪽 모두)와 **없는 것
  다운로드**; 라이브러리 필터(PS5 / PS4, 크기)와 정렬; 세이브의 별표와 메모를
  라이브러리 목록과 기록에도 표시.
- 새 버전을 테스트하는 사람을 위한 도움말의 **테스터 모드**
  ([테스터 안내서](../tests/TESTING-COMMUNITY.md) 참고). Chromebook에서는 PS5가 Linux
  앱에 연결할 수 없다는 점을 알려 주고 Android 앱 링크를 보여 줍니다.
- **GarlicSaves 무료 대기열 실시간 표시**: 다운로드, 업로드, 도움말 페이지의 한 줄이 무료 대기열이 닫힘·열림·가득 참 중
  어떤 상태인지, 가득 찬 대기열이 언제 다시 열리는지 알려 주고, 다시 열리면 카드가 초록색이 됩니다. 닫혀 있는 동안에는 전송이 바로
  멈추고 명확한 메시지가 나옵니다(Priority Queue 회원은 계속 진행). **설정 → Oracle → 탈옥 PS5 설정…**은
  도우미를 탈옥 PS5로 보내 키와 세이브 서비스를 테스트한 뒤 앱이 그쪽을 쓰도록 바꿉니다.
- **PS5를 찾을 수 없나요?** 도움말이 다섯 단계(PS5와 같은 네트워크, 방화벽, 빈
  포트, IPv6 링크 로컬, VPN)로 확인하고, 단계마다 초록·주황·빨강과 해당 조치를
  보여 주며, 입력한 주소의 PS5도 확인합니다. Windows에서는 **네트워크 복구**가
  흔한 원인(Windows 방화벽 창에서 취소를 누름, 공용 네트워크, 휴대용 버전의 옛
  규칙)을 관리자 승인 한 번으로 고칩니다. 공유기가 네트워크 전체 검색을 버리면
  앱이 네트워크의 주소마다 직접 물어봅니다.
  [docs/network-setup.md](../docs/network-setup.md)를 참고하세요.
- **무엇을 해야 할지 알려 주는 오류**: 인터페이스 언어로 쉬운 제목과 단계를
  보여 주고, 흔한 오류는 도움말에서 답을 줍니다. **PS5 화면에 코드가 떴나요?**는
  도움말에 입력한 PS5 코드를 설명하고
  [GarlicSaves 오류 조회](https://garlicsaves.com/tools/error-lookup) 링크를
  제공합니다. 활동 로그는 실행할 때마다 파일 하나로 디스크에도 저장되고, 충돌은
  다음 실행 때 보고됩니다.
- **업데이트 자동 설치**(Windows 설치판, Windows 휴대용 exe, Linux AppImage / .deb, macOS):
  새 버전을 내려받아 체크섬을 확인하고 설치한 뒤 다시 시작합니다.
- **PS5 상태 추적**: 전송이 끝날 때마다, 그리고 대기 중에는 30초마다 고른 PS5가
  응답하는지 확인하므로, PS5를 다시 시작한 직후에도 바로 페어링할 수 있습니다.
- **더 빠른 시작, 더 작은 크기**: 0.6.0부터 Electron 대신 Tauri, Rust, TypeScript로 만들어집니다. Windows 휴대용 exe가 113MB에서 26MB로 줄었습니다.
- **멈추는 업로드는 이제 그만**: 세이브를 보낸 뒤 PS5가 데이터 전송을 닫으면
  "another transfer is already running"으로 앱이 막히지 않고 업로드가 끝납니다.
  전송 중 앱이 흉내 내는 콘솔도 더 이상 두 번째 PS5로 보이지 않습니다.
- **더 빠른 백업과 전송**: 클릭 한 번으로 **모든 세이브 백업**, 그리고 세이브
  파일, 폴더, ZIP을 업로드 페이지에 끌어다 놓기("업로드 준비" 전에도 가능).
  PS5가 보내는 파일 이름은 알려진 몇몇 확장자만이 아니라 모두 유지됩니다
  (Phasmophobia, ".txt", ".json"…). 외부 세이브는 PS5(PPSA)나 PS4(CUSA) 게임
  ID를 받고 파일과 크기를 보여 줍니다. 세이브 ZIP은 파일을 폴더 안에 두어도
  됩니다. 업로드를 준비하는 중에 다운로드로 돌아가도 세이브 목록은 열린 채로
  남습니다.
- **이해하기 쉬운 업로드 목록**: 세이브를 PS5 사용자별로 묶고, 다른 계정의
  라이브러리 세이브는 그 계정 이름 아래에 두며, **사용자 새로 고침**으로 PS5에
  방금 추가한 사용자를 읽어옵니다.
- 모든 다운로드와 업로드의 **기록**(PS5, 사용자, 세이브, 시간, 실패 이유)과
  **이 세이브 다시 다운로드 / 다시 보내기**.
- **내 PS5, 내 이름으로**: PS5마다 이름과 색을 정하고, 사이드바에
  **GarlicSaves 상태**(내 대기열의 대기 작업, 온라인 워커)를 표시합니다. 클릭
  한 번이면 5초마다 새로 고쳐지는 전체 통계 패널이 열립니다. 무료 대기열(대기
  작업과 500개 한도 비교, 가득 차거나 닫히면 빨간색) 또는 Priority Queue를 쓰면
  내 우선 작업, 그리고 GarlicSaves의 모든 수치를 보여 줍니다. 사이드바와 패널은
  같은 대기열을 보여 줍니다.
- **PS5 오류 설명**: PS5가 오류로 전송을 끝내면 로그와 창에 코드(예:
  NW-102264), 그 의미, 해야 할 일을 보여 줍니다. 다른 계정용으로 다시 서명한
  세이브를 업로드할 때는 먼저 확인을 받습니다.
- **다른 PC로 설정 옮기기**(내보내기와 가져오기, GarlicSaves 키와 페어링은 제외),
  **직접 추가한 계정 ID**, 키보드 단축키, 검색과 필터가 있는 로그.
- **어떤 드라이브든 라이브러리**: FAT32나 exFAT 드라이브(USB 메모리, SD 카드)의
  라이브러리도 작동합니다. 파일을 링크할 수 없는 드라이브에서는 세이브를
  복사합니다.
- **업스트림에 보낸 수정**
  - "Remember PS5 pairing": PS5가 거부한 페어링은 따로 치워 두고 앱이 다시
    페어링합니다. 실행할 때마다 "download backend exited with status 1"로
    실패하지 않습니다
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), GarlicTransfer 0.4.23에 포함).
  - 다운로드 후 PS5가 세이브 번호를 다시 매겨도 "save manifest for entry …
    contains no files"로 업로드가 실패하지 않습니다
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), [#65](https://github.com/earthonion/GarlicTransfer/pull/65)에서).
  - macOS 빌드는 자체 Python을 포함하고, 브라우저가 열리지 않아도 설치를 인증할
    수 있습니다([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **설정의 GarlicSaves Priority Queue**: 계정에 우선권이 있는지, 요금제, 남은
  일수, 종료일, 갱신 여부를 보고, iPhone 앱의 후원자 카드처럼 앱 창 안에서
  가입·갱신·관리·해지할 수 있습니다.
- **명확한 키 오라클 오류**: 탈옥 PS5의 GarlicWorker가 키를 보내지 않으면
  ("0/40 bytes") 앱이 키 오라클 문제라고 알려 주고, 확인하거나 **원격 오라클
  사용**을 다시 켜라고 안내합니다. 꺼져 있을 때는 설정 → Oracle에 키를 어디서
  받는지 표시합니다.
- **Android**: 모든 버전에 같은 서명 키(0.5.0부터 덮어쓰기 업데이트), 업스트림과
  다른 자체 앱 ID, ZIP으로 **모두 백업**하고 되돌리기, 화면이 꺼져도 계속되는
  다운로드, 1.4 MB APK.
- **Android**: 전원 버튼 단계가 PS5 펌웨어 14.40 이상에서 작동하고, 세션 로그의
  **기술 세부 정보**(**로그 복사** 포함)로 전송이 멈춘 곳을 알 수 있습니다.
- **초보자를 위한 Android**: **도움말** 페이지가 표시가 된 스크린숏으로 단계마다
  설명합니다. 루팅된 휴대폰에서는 **root 허용**이 업로드에 필요한 Magisk,
  KernelSU, APatch 요청을 엽니다. Android 가상 머신에서도 PS5를 찾습니다(기억한
  PS5, 그다음 네트워크의 모든 주소).
- 네트워크 어댑터에 IPv6가 없는 하드웨어 ID 3 PS5로 **IPv4 업로드**
  ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **더 안정적인 GarlicSaves 작업**: 서버가 바쁘거나 잠깐 연결되지 않아도 데이터
  전송 세션이 끝나지 않습니다. 요청은 시간 제한을 두고 재시도하며, HTML 오류
  페이지는 읽기 쉬운 한 줄로 줄여 보여 줍니다.
- **공식 앱과 함께 실행**: 자체 데이터 폴더, 설치 파일, 업데이트 채널을 갖고,
  설정은 한 번만 가져오며, 업스트림 빌드를 "업데이트"로 제안하지 않습니다.
- 프로젝트를 만드는 사람들의 Ko-fi 페이지가 있는 설정의 **후원 카드**.
- **진단 도구**: `poc/dt_roundtrip_diff.py`([#5](https://github.com/earthonion/GarlicTransfer/pull/5))로 같은 세이브의 두 다운로드를
  비교합니다. 현재의 `Saves/` + `Transfer-Metadata/` 구조를 지원합니다.
- 데스크톱 앱과 나란히 있는 **네이티브 iOS 버전**([#70](https://github.com/earthonion/GarlicTransfer/pull/70), 알파)과 Android
  버전.
- **개발자용**: `npm run verify`(구문 검사, ESLint, 렌더러 공유 전역 변수 검사,
  Node·Python·네이티브 워커 테스트), [아키텍처 안내서](../docs/ARCHITECTURE.md),
  [변경 기록](../CHANGELOG.md).

## 기능

- 네트워크에서 PS5 콘솔을 찾거나 IP 주소를 직접 입력.
- PS5를 한 번 페어링한 뒤 홈 화면에서 세이브 탐색.
- 세이브 하나 또는 여러 개 다운로드. 세션을 열어 두고 계속 가능.
- 고른 사용자에게 여러 세이브를 한꺼번에 업로드.
- 검색, 가져오기, 내보내기, 복호화된 ZIP 내보내기가 되는 로컬 라이브러리.
- 세이브 편집기: 복호화, 파일 편집, 암호화, 다른 계정용 재서명, ReRegion.
- **클라우드 백업** (PC, Android, iOS): GarlicSaves Priority Queue 회원은 PlayStation Plus 없이도 암호화된 세이브를
  온라인에 25GB까지 보관할 수 있습니다. 파일은 GarlicSaves로만 가고 Sony로는 가지 않습니다.
- **세이브 골라 받기**: 다운로드 페이지의 「세이브 고르기…」는 게임 안의 세이브를 보여 주고 원하는 것만 다운로드합니다. **움직이는
  안내**가 PS5에서 할 일을 보여 주고, 위쪽 **진행 막대**(Android와 iOS에도 있음)가 각 단계를 표시합니다.
- **Save Editor** 페이지: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero, Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (PS4·PS5 세이브). 능력치, 3D 그림이 있는 모든
  아이템, 보관함, 보스, 스킬, 그리고 무적·무한 탄약·트로피 조건 같은 빠른 변경. 모든 변경은 목록에 표시되고 쓰기 전에 되돌릴 수
  있습니다. [@sekhnat](https://github.com/sekhnat),
  [@Noxde](https://github.com/Noxde), [@NotHGM](https://github.com/NotHGM)와
  [@alfizari](https://github.com/alfizari)의 에디터를 바탕으로 했고 나머지는 직접 만들었습니다.
  [save-editors](../src-tauri/core/data/save-editors/README.md) 참고.
  - **GTA VI**: 3D로 보는 차고의 자동차(추가, 부품, 도장 마감, 번호판)와 다른 인물의 외모. **God of War**: 수치를 편집할 수 있는 룬. **Bloodborne**: 혈정석, Gem Forge, 성배.
  - **GTA V**: 돈, 무기, 옷, 809대의 차량(GTA 온라인 차량 포함)의 도색과 부품, 미션, Strangers and Freaks, 감독
    모드.
  - 라이브러리의 세이브는 PS5 사용자 이름과 함께 계정별, 슬롯별로 정리됩니다.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). 이것은 수정된 버전이며 공식 버전이 아닙니다. 원작자가 만들거나 확인하거나 지원하지 않습니다.
- **안내형 세이브** 페이지: PS5 세이브를 커뮤니티 세이브(GarlicSaves의 Save DB)나 내 세이브로 바꿉니다. 먼저
  원본을 백업합니다. 로컬 워커(탈옥한 PS5)를 쓰면 GarlicSaves 계정 없이 모든 작업이 내 네트워크 안에서 끝납니다.
  GarlicSaves에는 커뮤니티 세이브 찾기를 직접 눌렀을 때만 연결합니다.
- 스킨(Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic)과
  커뮤니티 애드인, [SKINS.md](../docs/SKINS.md) 참고.
- 25개 언어 인터페이스: English, Čeština, Dansk, Deutsch, Ελληνικά, Español,
  Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk
  bokmål, Nederlands, Polski, Português(Brasil, Portugal), Română, Русский,
  Svenska, Türkçe, Українська, 简体中文, 繁體中文.
- [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) 덕분에
  오프라인에서도 PS4/PS5 게임 이름 표시.
- 몬스터 헌터 와일즈: 세이브 편집기에서 `data001Slot.bin`을 열면 헌터마다 아이템
  박스, 파우치, 장비 세트의 아이템을 읽기 전용 목록으로 표시
  ([#73](https://github.com/earthonion/GarlicTransfer/pull/73), Ollama 도우미 제외).

## 다운로드

최신 버전은 [릴리스 페이지](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)에서 받으세요:

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| 시스템 | 파일 |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe`(설치판) 또는 `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe`(설치 없이 아무 폴더에서나 실행. 버전마다 처음 실행할 때 한 번 압축을 풀고, 이후에는 바로 실행) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk`(업로드에는 root 필요) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa`(알파, ad-hoc 서명: SideStore, AltStore, Sideloadly, iloader로 설치) |

iOS 앱은 [`ios/`](../ios/README.md)에서 빌드됩니다. [@jxzvyy](https://github.com/jxzvyy)(이전 jxz4y)가 시작했고 2026년 12월에 작업을 중단했습니다. 버전 0.6.4부터 이곳에서 유지 관리합니다([관리자 가이드](../ios/MAINTAINER_GUIDE.md)). 다른 앱과 버전 번호가 같고, 업데이트는 이 저장소의 릴리스에서 찾습니다. Angel Garlic과 Enhanced Garlic은 대체 아이콘으로 선택할 수 있습니다.

> **0.6.3 이하를 쓰고 있나요?** 그 위에 0.6.4를 한 번 설치하세요. 앱이 더 이상 존재하지 않는 저장소에서 업데이트를 찾고 있었습니다. 세이브와 설정은 그대로 유지됩니다.

iPhone에서 업데이트를 받으려면 iPhone에서 아래 버튼 중 하나를 열어 서명 앱에
소스를 추가하세요:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>직접 복사할 소스 URL</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- 서명 앱에 jxz4y의 예전 소스가 아직 있다면 삭제하세요. 더 이상 응답하지 않으며, 서명 앱이 같은 앱의 두 번째 소스를 거부할 수 있습니다.
- AltStore PAL은 지원하지 않습니다. AltStore Classic이나 SideStore를 쓰세요.
- Sideloadly와 iloader는 소스 없이 릴리스의 IPA를 바로 설치합니다.

</details>

Windows 설치판, 휴대용 exe, AppImage / `.deb` / macOS는 시작할 때 나오는 안내나 설정 맨 아래의
**업데이트 확인**으로 스스로 업데이트합니다.

PS5와 PC가 같은 로컬 네트워크에 있어야 하고, GarlicSaves 계정이나 로컬 오라클용
탈옥 PS5 중 하나가 필요합니다.

> **GarlicSaves**: 무료 대기열에는 모두 합쳐 최대 500개의 작업이 대기할 수 있습니다. 가득 차면 잠시 닫혔다가 저절로 다시
> 열립니다. 우선 작업은 별도의 대기열을 사용합니다. 페어링과 전송에는 PPR 키가 필요합니다. 현재 12시간마다 15개가 무료입니다. 남은
> 수는 GarlicSaves의 Account 페이지에 나옵니다. 클라우드는 자동 갱신되는 월간 요금제와 65일, 4개월, 1년 요금제에
> 포함됩니다. [Priority Queue](https://garlicsaves.com/donate/priority).

## 빠른 시작

콘솔 페이지의 **시작하기** 체크리스트가 아래 단계를 안내하고, 끝난 단계는 초록색으로
바꿉니다:

1. **설정 → Oracle**에서 **이 설치 인증**을 누르고
   [GarlicSaves](https://garlicsaves.com/register) 계정으로 승인합니다.
2. **콘솔**에서 **PlayStation 찾기**를 누르고 콘솔을 골라 페어링합니다.
3. **다운로드**로 세이브를 PC에 복사하고, **업로드**로 다시 보냅니다. PS5에 이미
   있는 세이브를 바꾸려면 업로드 페이지의 **내 PS5에 이미 있는 세이브 교체**를
   사용하세요.

**Android에서는** 위쪽의 **?**(또는 탐색의 **처음이신가요? 사용 방법 보기**)를
누르세요. 도움말 페이지가 표시가 된 스크린숏으로 단계마다 안내합니다.
다운로드는 root 없이 되고, 업로드에는 root가 필요하며, 업로드 페이지의
**root 허용**이 root 요청(Magisk, KernelSU, APatch)을 엽니다. Android 가상
머신에서 검색으로 찾지 못하면 PS5의 IP 주소를 입력하세요.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

[사용자 안내서](../docs/USER-GUIDE.md)에서 각 단계, 계정 ID와 페어링 옵션, 업로드,
로컬 라이브러리, 문제 해결을 다룹니다.

<details>
<summary><b>활동 로그</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>GarlicSaves 무료 대기열 실시간 표시</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>설정: GarlicSaves Priority Queue</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>설정 → Oracle: 탈옥 PS5 설정</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>GarlicSaves 통계(5초마다)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>설정: 프로젝트 후원</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## 소스에서 빌드

필요한 것: Rust, Node.js 22 이상(22 권장), Python 3.10 이상.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| 명령 | 용도 |
| --- | --- |
| `npm run verify` | 아래 전부, CI와 동일. |
| `npm run lint` | ESLint와 렌더러 공유 전역 변수 검사. |
| `npm test` | Node, PowerShell(설치된 경우), Python, 네이티브 워커 테스트. |
| `npm run preview` | 가상의 콘솔과 세이브로 브라우저(http://127.0.0.1:4173/)에서 인터페이스 미리 보기(`?language=ko`, `&page=settings`, `&skin=cmp`; 다른 포트: `npm run preview -- 4174`). PS5에 연결하지 않고 `config.ini`도 쓰지 않습니다. |
| `npm run dist` / `dist:portable` | 설치 파일(포함된 Windows용 Python은 [build/windows/build.bat](../build/windows/build.bat) 참고). |

Linux에서는 업로드할 때 `pkexec`(PolicyKit)로 1004–1006번 포트를 엽니다. 앱 전체를
root로 실행하지 마세요.

프로젝트 구조:

| 폴더 | 내용 |
| --- | --- |
| `src-tauri/`, `src/` | 데스크톱 앱. `src/enhanced/`에 GarlicTransfer Enhanced가 더한 모든 것이 있습니다 |
| `poc/` | Python 백엔드(데이터 전송 프로토콜, 라이브러리, 세이브 편집기) |
| `android/`, `ios/` | 모바일 버전 |
| `build/` | 패키징 리소스(아이콘, Linux, macOS, `build/windows/`) |
| `scripts/` | 검사, 번역 도구, 테스트 실행기 |
| `tests/node/`, `tests/python/`, `tests/powershell/` | 테스트. `tests/TESTING-COMMUNITY.md`는 테스터 안내서 |
| `readme/` | 이 README의 앱 나머지 24개 언어판 |
| `examples/` | 스킨 예시와 템플릿 |
| `docs/` | 사용자 안내서, 아키텍처, 스킨 형식, 보고서 |

설정, GarlicSaves 자격 증명, 세이브, 로그(`config.ini`, `dt_downloads/`, `*.log`)는
Git이 무시하므로 커밋에 들어가지 않습니다.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md)에서 Tauri 앱, Python 백엔드,
오라클이 어떻게 맞물리는지, 업스트림 GarlicTransfer의 새 버전을 어떻게 병합하는지
설명합니다.

## 프로젝트 후원

GarlicTransfer Enhanced는 무료입니다. 진행 상황을 지켜 주었다면, 이것을 가능하게
하는 사람들을 후원할 수 있습니다:

| 누구 | 하는 일 | 후원 |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves와 그 호스팅 | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | 자원봉사 워커 대기열 | [Priority Queue](https://garlicsaves.com/donate/priority)(더 빠른 작업. 앱에서: 설정 → GarlicSaves Priority Queue) |

같은 링크가 **설정 → 프로젝트 후원**에도 있습니다.

## 감사의 말

GarlicTransfer Enhanced는 GarlicTransfer와 아래 분들 덕분에 존재합니다. 모든
릴리스에도 함께 적습니다.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves, 자원봉사 워커 네트워크
  ([Ko-fi](https://ko-fi.com/earthonion)). 앱 아이콘은
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)의
  GarlicSaves 마늘을 현대적으로 다시 그린 것입니다
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP)(Skiller): 업스트림의 스킨, CMP 레이아웃, 세이브 편집기 등 많은 것,
  그리고 Enhanced의 [#71](https://github.com/earthonion/GarlicTransfer/pull/71)
  (페어링 / 다시 페어링 / 삭제, 편집기 파일을 AppData 밖으로).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): iOS 앱([#70](https://github.com/earthonion/GarlicTransfer/pull/70), [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) 0.4.30까지)과 유지 관리 가이드를 만들었습니다. 현재는 [@Rival99900](https://github.com/Rival99900)이(가) 유지 관리합니다.
- [@m2k7m](https://github.com/m2k7m): iOS 앱이 사용하는 [ReRegion](https://github.com/m2k7m/re-region-web).
- **nobunaga_ita**(Discord): 탈옥 PS5에서 로컬 워커를 테스트합니다.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced([Ko-fi](https://ko-fi.com/rival960)).
- 업스트림 기여자: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911), 그리고 Discord에서 문제를 알려 주거나 로그를 보내 준 모든 분.
- Enhanced에 병합한 풀 리퀘스트: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)),
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73)의 와일즈 인벤토리 읽기.
- 몬스터 헌터 와일즈 아이템 이름: [@kvasszn](https://github.com/kvasszn)의 [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor).
- 세이브 편집기: [@alfizari](https://github.com/alfizari)의 Dark Souls I, II, III, Elden Ring, Nightreign 편집기 (Apache-2.0, MIT), `src-tauri/core/src/save_editors/`에 새로 작성.
- PS4/PS5 타이틀 데이터: [@andshrew](https://github.com/andshrew)의 [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles)(MIT).

## 라이선스

GarlicTransfer와 같은 GPL-3.0입니다. [LICENSE](../LICENSE)를 참고하세요. 포함된
타이틀 데이터는 자체 MIT 라이선스를 유지합니다
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
