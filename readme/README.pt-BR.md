<div align="center">

<img src="../docs/images/icon.svg" alt="GarlicTransfer Enhanced" width="128" height="128">

# GarlicTransfer Enhanced

**Baixe os saves do seu PS5 no PC e envie-os de volta, sem jailbreak.**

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

[English](../README.md) | [简体中文](README.zh-CN.md) | [繁體中文](README.zh-TW.md) | [Čeština](README.cs.md) | [Dansk](README.da.md) | [Deutsch](README.de.md) | [Ελληνικά](README.el.md) | [Español](README.es.md) | [Suomi](README.fi.md) | [Français](README.fr.md) | [Magyar](README.hu.md) | [Bahasa Indonesia](README.id.md) | [Italiano](README.it.md) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Norsk bokmål](README.nb.md) | [Nederlands](README.nl.md) | [Polski](README.pl.md) | **Português (Brasil)** | [Português (Portugal)](README.pt-PT.md) | [Română](README.ro.md) | [Русский](README.ru.md) | [Svenska](README.sv.md) | [Türkçe](README.tr.md) | [Українська](README.uk.md)

</div>

*Tradução do [README em inglês](../README.md); em caso de diferença, vale a versão em inglês.*

O GarlicTransfer Enhanced é um fork do [GarlicTransfer](https://github.com/earthonion/GarlicTransfer)
de earthonion. Ele conversa com o PS5 pelo protocolo Data Transfer da Sony para
baixar contêineres de save para um PC, editá-los e enviá-los de volta a um
console com o firmware mais recente. As chaves PPR vêm dos workers voluntários do
GarlicSaves ou do seu próprio PS5 desbloqueado (jailbreak).

> [!NOTE]
> **O PS5 precisa estar no firmware mais recente.** Não use com esta ferramenta
> um DNS que bloqueie os servidores da Sony (mesmo aviso do GarlicTransfer).

> [!IMPORTANT]
> Este é um software de pesquisa. **Faça backup dos seus saves antes de
> enviar.** Um envio pode sobrescrever ou remover dados do console, e o processo
> pede que você apague os saves originais antes. A página **Ajuda** do app
> explica por quê.

> [!NOTE]
> O GarlicTransfer Enhanced é instalado ao lado do GarlicTransfer oficial. Na
> primeira execução, ele copia suas configurações do GarlicTransfer, os nomes de
> contas salvos e os pareamentos de PS5. Os saves vão para
> `Documents/GarlicTransferEnhanced`; a página Biblioteca oferece copiar os de
> `Documents/GarlicTransfer` (os originais são mantidos). Autorize a nova
> instalação uma vez em **Configurações → Oracle**.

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

## O que o Enhanced adiciona

Em comparação com o GarlicTransfer 0.4.38. As versões do Enhanced seguem a
numeração do GarlicTransfer e ficam acima da versão mais recente dele, por isso a
primeira é a **0.4.30**.

- **Feito para iniciantes**
  - Garlic Classic é a skin padrão.
  - Uma lista "Primeiros passos" na página Console, etapas "Como funciona" em
    Baixar e Enviar, e uma página **Ajuda** com busca (primeira transferência,
    segurança, GarlicSaves, OFW e JB, saves de PS4, Account ID, mensagens
    comuns) e um formulário **Relatar um problema** que exporta um relatório de
    erro sem dados pessoais.
  - Um assistente na página Enviar para substituir um save que já está no PS5
    (guardar uma cópia, apagá-lo no PS5, enviar).
  - Um registro de atividade legível e colorido: cada etapa da transferência em
    palavras simples (lista de saves recebida, pronto para baixar, saves
    enviados, o PS5 fechando o Data Transfer), uma frase clara para erros
    comuns, linhas do protocolo só com "Mostrar detalhes técnicos".
  - Confirmações em uma janela do próprio app, nas cores da skin, em vez das
    caixas de mensagem do Windows.
  - A interface em 25 idiomas.
- **Os saves mantêm a data**: um save enviado ao PS5 mostra a data real, não
  mais 1/1/1970, e um download mantém no arquivo a data do PS5.
- **Saves externos de PS4 com a chave**: **Adicionar save externo…** pega o save
  e o `.bin` juntos, e adiciona sozinho o `.bin` que está ao lado do save
  escolhido, também ao arrastar.
- **Um pareamento que espera a fila**: **Configurações → O pareamento espera
  até** 5 a 30 minutos, no PC, Android e iOS; uma fila longa do GarlicSaves não
  o interrompe mais.
- **Enviar um por um**: cada save é uma transferência própria, uma falha não
  para os seguintes, e o Histórico agrupa a fila.
- **Comparar com a Biblioteca** depois de Navegar (só no PS5, só neste PC, nos
  dois) com **Baixar o que falta**; filtros da Biblioteca (PS5 / PS4, tamanho)
  e ordenação; a estrela e a nota de um save na lista da Biblioteca e no
  Histórico.
- **Modo testador** na Ajuda para quem testa versões novas (veja a
  [ficha do testador](../tests/TESTING-COMMUNITY.md)); em um Chromebook, o app
  explica que o PS5 não alcança apps Linux e indica o app Android.
- **Fila gratuita do GarlicSaves ao vivo**: uma linha em Baixar, Enviar e
  Ajuda diz se a fila gratuita está fechada, aberta ou cheia, e quando uma
  fila cheia reabre; os cartões ficam verdes quando ela reabre. Enquanto está
  fechada, as transferências param na hora com uma mensagem clara (membros da
  Priority Queue continuam). **Configurações → Oracle → Configurar um PS5 com
  jailbreak…** envia o helper a um PS5 com jailbreak, testa as chaves e os
  serviços de save e então muda o app para ele.
- **O PS5 não é encontrado?** A Ajuda verifica em cinco etapas (mesma rede que
  o PS5, firewall, portas livres, IPv6 link-local, VPN), cada uma verde,
  laranja ou vermelha com sua ação, e o PS5 no endereço dele; no Windows,
  **Reparar a rede** corrige as causas comuns (um Cancelar na janela do
  firewall do Windows, uma rede Pública, regras antigas de versões portáteis)
  com uma única aprovação de administrador. Quando o roteador descarta buscas
  na rede inteira, o app pergunta a cada endereço. Veja
  [docs/network-setup.md](../docs/network-setup.md).
- **Erros que dizem o que fazer**: um título simples e as etapas, no idioma da
  interface, e uma resposta da Ajuda para os erros comuns; **Um código na tela
  do PS5?** explica um código do PS5 digitado na Ajuda, com um link para a
  [busca de erros do GarlicSaves](https://garlicsaves.com/tools/error-lookup). O
  registro de atividade também é salvo no disco, um arquivo por execução, e uma
  falha é informada na próxima abertura.
- **As atualizações se instalam sozinhas** (instalador do Windows, exe portátil
  do Windows, AppImage / .deb do Linux, macOS): o app baixa a nova versão, confere o checksum,
  instala e reinicia.
- **Acompanha o PS5**: depois de cada transferência e a cada 30 segundos em
  repouso, o app verifica se o PS5 escolhido ainda responde, então o pareamento
  volta a funcionar logo depois que o PS5 reinicia.
- **Abre mais rápido e ocupa menos espaço**: desde a 0.6.0 o app é feito com
  Tauri, Rust e TypeScript em vez de Electron. O exe portátil do Windows
  passou de 113 MB para 26 MB.
- **Chega de envios travados**: depois que os saves são enviados, um PS5 que
  fecha o Data Transfer encerra o envio em vez de travar o app com "another
  transfer is already running". O console que o app emula durante uma
  transferência não aparece mais como um segundo PS5.
- **Backup e envio mais rápidos**: **Fazer backup de todos os saves** em um
  clique, e arraste um arquivo de save, uma pasta ou um ZIP para a página
  Enviar, mesmo antes de Preparar envio. Todo nome de arquivo que o PS5 envia é
  mantido (Phasmophobia, ".txt", ".json"…), não só alguns sufixos conhecidos.
  Saves externos aceitam um ID de jogo de PS5 (PPSA) ou PS4 (CUSA) e mostram
  seus arquivos e tamanho; um ZIP pode guardar os arquivos em uma pasta. Voltar
  para Baixar enquanto um envio é preparado mantém a lista de saves aberta.
- **Uma lista de envio que faz sentido**: saves agrupados por usuário do PS5,
  saves da Biblioteca de outra conta sob o nome dessa conta, e **Atualizar
  usuários** para ler um usuário recém-adicionado ao PS5.
- **Histórico** de cada download e envio (PS5, usuário, saves, horário, motivo
  de uma falha) com **Baixar / Enviar estes saves de novo**.
- **Seu PS5, seus nomes**: um nome e uma cor para cada PS5, e o **status do
  GarlicSaves** (jobs esperando na sua fila, workers online) na barra lateral,
  com um painel de estatísticas completo a um clique, atualizado a cada 5
  segundos: a fila gratuita (jobs esperando frente ao limite de 500, em
  vermelho quando cheia ou fechada) ou, com a Priority Queue, seus jobs
  prioritários, além de todos os números do GarlicSaves. A barra lateral e o
  painel mostram a mesma fila.
- **Erros do PS5 explicados**: quando o PS5 encerra uma transferência com um
  erro, o registro e uma janela mostram o código (como NW-102264), o que ele
  significa e o que fazer. O envio de um save reassinado para outra conta pede
  confirmação antes.
- **Configurações para outro PC** (exportar e importar, nunca a chave do
  GarlicSaves nem os pareamentos), qualquer **Account ID adicionado à mão**,
  atalhos de teclado e um registro com busca e filtros.
- **Biblioteca em qualquer disco**: uma Biblioteca em um disco FAT32 ou exFAT
  (pen drive, cartão SD) funciona; os saves são copiados onde o disco não
  consegue vincular arquivos.
- **Correções enviadas ao upstream**
  - "Remember PS5 pairing": um pareamento que o PS5 recusa é deixado de lado e o
    app pareia de novo, em vez de falhar a cada execução com "download backend
    exited with status 1"
    ([#74](https://github.com/earthonion/GarlicTransfer/pull/74), no GarlicTransfer 0.4.23).
  - O envio não falha mais com "save manifest for entry … contains no files"
    quando o PS5 renumerou os saves depois do seu download
    ([#45](https://github.com/earthonion/GarlicTransfer/issues/45), de [#65](https://github.com/earthonion/GarlicTransfer/pull/65)).
  - As versões para macOS trazem o próprio Python, e autorizar uma instalação
    funciona mesmo quando o navegador não abre
    ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)).
- **Priority Queue do GarlicSaves nas Configurações**: veja se sua conta tem
  prioridade, o plano, os dias restantes, a data de término e a renovação, e
  assine, renove, gerencie ou cancele em uma janela do app, como o cartão de
  apoiador do app de iPhone.
- **Erros claros do oráculo de chaves**: quando o GarlicWorker em um PS5 com
  jailbreak não envia chaves ("0/40 bytes"), o app nomeia o oráculo de chaves e
  sugere verificá-lo ou religar **Usar oráculo remoto**; Configurações → Oracle
  diz de onde vêm as chaves quando ele está desligado.
- **Android**: uma única chave de assinatura para todas as versões (as
  atualizações instalam por cima a partir da 0.5.0), um ID de app próprio ao
  lado do upstream, **Fazer backup de tudo** em um ZIP e de volta, downloads que
  continuam com a tela desligada e um APK de 1,4 MB.
- **Android**: a etapa do botão liga/desliga funciona no firmware 14.40 do PS5
  ou posterior, e os **Detalhes técnicos** no registro da sessão (com **Copiar
  registro**) mostram onde uma transferência para.
- **Android para iniciantes**: uma página **Ajuda** explica cada etapa com
  capturas marcadas; em um celular com root, **Conceder root** abre o pedido do
  Magisk, KernelSU ou APatch de que o envio precisa; os PS5 são encontrados até
  a partir de uma VM Android (PS5 lembrados, depois cada endereço da rede).
- **Envio por IPv4** para um PS5 com hardware ID 3 cujo adaptador de rede não
  tem IPv6 ([#72](https://github.com/earthonion/GarlicTransfer/issues/72)).
- **Jobs do GarlicSaves mais estáveis**: um servidor ocupado ou fora do ar por
  um instante não encerra mais a sessão de Data Transfer. As requisições são
  repetidas com limite de tempo, e páginas de erro HTML viram uma linha legível.
- **Roda ao lado do app oficial** com pasta de dados, instaladores e canal de
  atualização próprios; importa suas configurações uma vez e nunca oferece uma
  versão do upstream como "atualização".
- **Cartão de apoio nas Configurações** com as páginas do Ko-fi das pessoas por
  trás do projeto.
- **Diagnóstico**: `poc/dt_roundtrip_diff.py` ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)) compara dois downloads do
  mesmo save, agora com a estrutura atual `Saves/` + `Transfer-Metadata/`.
- **Port nativo para iOS** ([#70](https://github.com/earthonion/GarlicTransfer/pull/70), alfa) e o port Android, ao lado do app de
  desktop.
- **Para desenvolvedores**: `npm run verify` (verificação de sintaxe, ESLint,
  verificação dos globais compartilhados do renderer, testes de Node, Python e
  do worker nativo), um [guia de arquitetura](../docs/ARCHITECTURE.md) e um
  [changelog](../CHANGELOG.md).

## Recursos

- Encontrar consoles PS5 na sua rede ou digitar um endereço IP à mão.
- Parear um PS5 uma vez e depois navegar pelos saves a partir da tela inicial.
- Baixar um ou vários saves; manter a sessão aberta para mais.
- Enviar vários saves de uma vez para o usuário que você escolher.
- Biblioteca local com busca, importação, exportação e exportação ZIP
  descriptografada.
- Editor de saves: descriptografar, editar arquivos, criptografar, reassinar
  para outra conta, ReRegion.
- **Backups na nuvem** (PC, Android, iOS): membros da Priority Queue do GarlicSaves têm 25 GB
  para guardar os saves criptografados online, sem PlayStation Plus. Os
  arquivos vão para o GarlicSaves, nunca para a Sony.
- **Escolher saves**: na página Download, “Escolher saves…” mostra os saves de
  um jogo e baixa só os que você quer. **Guias animados** mostram o que fazer no
  PS5, e a **barra de progresso** no topo (também no Android e iOS) acompanha
  cada etapa.
- Página **Save Editor**: Grand Theft Auto VI, V, Need for Speed Rivals, Hot
  Pursuit Remastered, God of War (2018), Ragnarök + Valhalla, III Remastered,
  Bloodborne, Sekiro, Demon's Souls (2020), Dark Souls I, II, III, Elden Ring,
  Nightreign, Lies of P, Black Myth: Wukong, Phantom Blade Zero,
  Crimson Desert, Rise of the Ronin, Kingdom Hearts III, Dragon Quest III HD-2D, Star Wars: Galactic Racer, Aliens: Fireteam Elite 1 + 2, Detroit: Become Human, Clair Obscur: Expedition 33, Ghost of Tsushima, Ghost of Yōtei, Dying Light 1 + 2, The Beast, Marvel's Midnight Suns, Satisfactory, Captain Tsubasa II, Marvel's Spider-Man 1 + 2, Miles Morales, Silent Hill 2, f, Forza Horizon 5, Solo Leveling: ARISE OVERDRIVE, Dynasty Warriors 9 Empires, Kingdom Come: Deliverance I + II, Palworld, Monster Hunter Rise, Onimusha 2, Immortals Fenyx Rising, Dragon Ball Z: Kakarot, Xenoverse 1 + 2, FighterZ, Sparking! ZERO, PixelJunk Monsters 2, Hogwarts Legacy, Wuchang: Fallen Feathers, Assassin's Creed (II – Shadows, Black Flag
  Resynced), 7 Days to Die, The Witcher
  3, Devil May Cry 1, 2, 3 HD, 4 Special Edition, 5, DmC, GTA: The Trilogy (III, Vice
  City, San Andreas), Resident Evil 0, HD Remaster, 2, 3, Code: Veronica X, 4
  (2005 + remake), 5, 6, 7, Village, Requiem (saves de PS4 e PS5). Atributos,
  todos os itens com uma imagem 3D, baú, chefes, habilidades e mudanças
  rápidas: modo deus, munição infinita, o que um troféu pede. Cada mudança
  aparece em uma lista e pode ser desfeita antes de gravar. A partir dos
  editores de [@sekhnat](https://github.com/sekhnat),
  [@Noxde](https://github.com/Noxde), [@NotHGM](https://github.com/NotHGM) e
  [@alfizari](https://github.com/alfizari); os outros são nossos, veja
  [save-editors](../src-tauri/core/data/save-editors/README.md).
  - **GTA VI**: os carros da garagem em 3D (adicionar, peças, acabamento,
    placa) e a aparência de outros personagens. **God of War**: runas com
    atributos editáveis. **Bloodborne**: gemas de sangue, Gem Forge, cálices.
  - **GTA V**: dinheiro, armas, roupas, 809 veículos (também os do GTA Online)
    com pintura e peças, missões, Estranhos e Doidos, Modo Diretor.
  - Os saves da Biblioteca aparecem por conta e por espaço, com o nome do
    usuário do PS5.
  - GTA VI: Based on Save Garage by NotHGM (https://github.com/NotHGM/save-garage). Esta é uma versão modificada, não a oficial: o autor não a faz, não a verifica e não dá suporte a ela.
- Página **Save guiado**: troque um save do PS5 por um da comunidade (Save DB
  do GarlicSaves) ou pelo seu, com um backup do original antes. Com um worker
  local (um PS5 desbloqueado), tudo fica na sua rede, sem conta do
  GarlicSaves; só a busca de saves da comunidade contata o GarlicSaves, e só
  quando você pede.
- Skins (Spicy Garlic, Chill Onion, Onion, Green Onion, Evil Onion, Classic) e
  complementos da comunidade, veja [SKINS.md](../docs/SKINS.md).
- Interface em 25 idiomas: English, Čeština, Dansk, Deutsch, Ελληνικά, Español,
  Suomi, Français, Magyar, Bahasa Indonesia, Italiano, 日本語, 한국어, Norsk
  bokmål, Nederlands, Polski, Português (Brasil e Portugal), Română, Русский,
  Svenska, Türkçe, Українська, 简体中文 e 繁體中文.
- Nomes de jogos de PS4/PS5 offline graças ao
  [PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles).
- Monster Hunter Wilds: uma lista somente leitura dos itens da caixa, das
  bolsas e dos equipamentos de cada caçador, ao abrir `data001Slot.bin` no
  editor de saves ([#73](https://github.com/earthonion/GarlicTransfer/pull/73),
  sem o assistente Ollama).

## Download

Pegue a versão mais recente na [página de releases](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest):

[![Latest release](https://img.shields.io/github/v/release/Rival99900/GarlicTransferEnhanced?label=latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![Downloads of the latest release](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/latest/total?label=downloads%40latest)](https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest)
[![All downloads](https://img.shields.io/github/downloads/Rival99900/GarlicTransferEnhanced/total?label=all%20downloads)](https://github.com/Rival99900/GarlicTransferEnhanced/releases)

| Sistema | Arquivo |
| --- | --- |
| Windows 10/11 | `GarlicTransferEnhanced-<version>-Windows-Setup-x64.exe` (instalador) ou `GarlicTransferEnhanced-<version>-Windows-Portable-x64.exe` (sem instalação, rode de qualquer pasta; a primeira execução de uma versão a descompacta uma vez, as seguintes são imediatas) |
| macOS | `GarlicTransferEnhanced-<version>-macOS-universal.dmg` |
| Linux | `GarlicTransferEnhanced-<version>-Linux-x64.AppImage` |
| Ubuntu, Debian, Mint, Chromebook (Intel, AMD) | `GarlicTransferEnhanced-<version>-Ubuntu-Debian-Chromebook-x64.deb` |
| Chromebook (ARM), Raspberry Pi | `GarlicTransferEnhanced-<version>-Chromebook-RaspberryPi-arm64.deb` |
| Android | `GarlicTransferEnhanced-<version>-Android.apk` (o envio precisa de root) |
| iPhone / iPad | `GarlicTransferEnhanced-<version>-iPhone-iPad.ipa` (alfa, assinado ad hoc: instale com SideStore, AltStore, Sideloadly ou iloader) |

O app de iOS é compilado a partir de [`ios/`](../ios/README.md). [@jxzvyy](https://github.com/jxzvyy) (antes jxz4y) começou o app e parou de trabalhar nele em dezembro de 2026: ele é mantido aqui desde a versão 0.6.4 ([guia do mantenedor](../ios/MAINTAINER_GUIDE.md)). Tem o mesmo número de versão dos outros apps e encontra as atualizações nos lançamentos deste repositório. Angel Garlic e Enhanced Garlic estão disponíveis como ícones alternativos.

> **Vem da 0.6.3 ou anterior?** Instale a 0.6.4 por cima uma vez: o app procurava atualizações em um repositório que não existe mais. Seus saves e configurações ficam.

Para receber as atualizações no iPhone, abra um destes botões no iPhone para
adicionar a fonte ao seu app de assinatura:

<p>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=sidestore"><img src="https://img.shields.io/badge/SideStore-Add%20Source-6854D9?style=for-the-badge" alt="Add source to SideStore"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=altstore"><img src="https://img.shields.io/badge/AltStore%20Classic-Add%20Source-198754?style=for-the-badge" alt="Add source to AltStore Classic"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=feather"><img src="https://img.shields.io/badge/Feather-Add%20Source-3478F6?style=for-the-badge" alt="Add source to Feather"></a>
  <a href="https://altdirect.app/?url=https%3A%2F%2Fgithub.com%2FRival99900%2FGarlicTransferEnhanced%2Freleases%2Flatest%2Fdownload%2Faltstore-source.json&amp;r=livecontainer"><img src="https://img.shields.io/badge/LiveContainer-Add%20Source-475569?style=for-the-badge" alt="Add source to LiveContainer"></a>
</p>

<details>
<summary><strong>URL da fonte para copiar à mão</strong></summary>

```text
https://github.com/Rival99900/GarlicTransferEnhanced/releases/latest/download/altstore-source.json
```

- Se a fonte antiga do jxz4y ainda estiver no seu app de assinatura, remova-a: ela não responde mais, e um app de assinatura pode recusar uma segunda fonte para o mesmo app.
- O AltStore PAL não é suportado; use o AltStore Classic ou o SideStore.
- Sideloadly e iloader instalam o IPA da release (sem fonte).

</details>

O instalador do Windows, o exe portátil e o AppImage / `.deb` / macOS se atualizam sozinhos pelo
aviso mostrado ao abrir ou por **Procurar atualizações** no fim das
Configurações.

Você precisa de um PS5 e um PC na mesma rede local, e de uma conta GarlicSaves ou
um PS5 com jailbreak para o oráculo local.

> **GarlicSaves**: A fila gratuita comporta até 500 trabalhos em espera,
> divididos entre todos. Quando enche, fecha por um tempo e reabre sozinha.
> Trabalhos prioritários usam uma fila separada. O pareamento e as
> transferências usam chaves PPR: por enquanto, 15 são gratuitas a cada 12
> horas. A página Account do GarlicSaves mostra o que resta. A nuvem vem no
> plano mensal com renovação e nos planos de 65 dias, 4 meses e 1 ano. [Priority
> Queue](https://garlicsaves.com/donate/priority).

## Início rápido

A lista **Primeiros passos** na página Console guia você por estas etapas e
deixa cada uma verde quando concluída:

1. Em **Configurações → Oracle**, clique em **Autorizar esta instalação** e
   aprove com sua conta [GarlicSaves](https://garlicsaves.com/register).
2. Em **Console**, clique em **Encontrar PlayStations**, escolha seu console e
   pareie.
3. Use **Baixar** para copiar saves para o PC e **Enviar** para mandá-los de
   volta. Para substituir um save que já está no PS5, use **Substituir um save
   que já está no meu PS5** na página Enviar.

**No Android**, toque no **?** no topo (ou em **Novo por aqui? Veja como
funciona** em Descobrir): a página Ajuda explica cada etapa com capturas
marcadas. Baixar funciona sem root; enviar precisa de root, e **Conceder root**
na página Enviar abre o pedido de root (Magisk, KernelSU ou APatch). Em uma VM
Android, digite o endereço IP do PS5 se a busca não encontrar nada.

<img src="../docs/images/android-help-root.webp" alt="Android: the Help page, Discover with its help link, and Upload asking for root">

O [guia do usuário](../docs/USER-GUIDE.md) cobre cada etapa, o Account ID e as
opções de pareamento, os envios, a biblioteca local e a solução de problemas.

<details>
<summary><b>Registro de atividade</b></summary>
<br>
<img src="../docs/images/activity-log.webp" alt="Activity log with plain messages">
</details>

<details open>
<summary><b>Fila gratuita do GarlicSaves ao vivo</b></summary>
<br>
<img src="../docs/images/free-queue-open.webp" alt="Download page: the GarlicSaves free queue is open again, with its live status line">
<br><br>
<img src="../docs/images/free-queue-full.webp" alt="Help: the free queue is full right now and reopens in about 12 minutes">
</details>

<details>
<summary><b>Configurações: Priority Queue do GarlicSaves</b></summary>
<br>
<p>
  <img src="../docs/images/priority-queue.webp" alt="Priority Queue card: not taken, with the three GarlicSaves plans (24-hour pass, 30 days unlimited, 65-day Supporter)" width="49%">
  <img src="../docs/images/priority-queue-active.webp" alt="Priority Queue card: a 24-hour pass with its API jobs left, plan and end time" width="49%">
</p>
</details>

<details>
<summary><b>Configurações → Oracle: configurar um PS5 com jailbreak</b></summary>
<br>
<img src="../docs/images/jailbroken-ps5-oracle.webp" alt="Set up a jailbroken PS5: helper sent, transfer keys and save services checked">
</details>

<details>
<summary><b>Estatísticas do GarlicSaves (a cada 5 segundos)</b></summary>
<br>
<img src="../docs/images/garlicsaves-stats.webp" alt="GarlicSaves statistics panel: free queue, workers online, jobs by operation">
</details>

<details>
<summary><b>Configurações: apoiar o projeto</b></summary>
<br>
<img src="../docs/images/settings-support.webp" alt="Support the project card in Settings">
</details>

## Compilar a partir do código-fonte

Requisitos: Rust, Node.js 22+ (22 recomendado), Python 3.10+.

```bash
git clone https://github.com/Rival99900/GarlicTransferEnhanced.git
cd GarlicTransferEnhanced
npm ci
python3 -m venv .venv && . .venv/bin/activate   # Windows: .venv\Scripts\activate
pip install -r requirements.txt
npm start
```

| Comando | Para que serve |
| --- | --- |
| `npm run verify` | Tudo o que vem abaixo, como na CI. |
| `npm run lint` | ESLint e a verificação dos globais compartilhados do renderer. |
| `npm test` | Testes de Node, PowerShell (se instalado), Python e do worker nativo. |
| `npm run preview` | A interface em um navegador em http://127.0.0.1:4173/ com consoles e saves simulados (`?language=pt-BR`, `&page=settings`, `&skin=cmp`; outra porta: `npm run preview -- 4174`). Nunca se conecta a um PS5 nem grava `config.ini`. |
| `npm run dist` / `dist:portable` | Instaladores (veja [build/windows/build.bat](../build/windows/build.bat) para o Python do Windows incluído). |

No Linux, os envios abrem as portas 1004–1006 via `pkexec` (PolicyKit); não rode
o app inteiro como root.

Estrutura do projeto:

| Pasta | Conteúdo |
| --- | --- |
| `src-tauri/`, `src/` | App de desktop; `src/enhanced/` contém tudo o que o GarlicTransfer Enhanced adiciona |
| `poc/` | Backend em Python (protocolo Data Transfer, biblioteca, editor de saves) |
| `android/`, `ios/` | Ports móveis |
| `build/` | Recursos de empacotamento (ícones, Linux, macOS, `build/windows/`) |
| `scripts/` | Verificações, ferramentas de tradução, executores de testes |
| `tests/node/`, `tests/python/`, `tests/powershell/` | Testes; `tests/TESTING-COMMUNITY.md` é a ficha dos testadores |
| `readme/` | Este README nos outros 24 idiomas do app |
| `examples/` | Exemplos e modelo de skins |
| `docs/` | Guia do usuário, arquitetura, formato das skins, relatórios |

Suas configurações, credenciais do GarlicSaves, saves e registros (`config.ini`,
`dt_downloads/`, `*.log`) são ignorados pelo Git, então nunca acabam em um
commit.

[docs/ARCHITECTURE.md](../docs/ARCHITECTURE.md) explica como o app Tauri, o
backend em Python e os oráculos se encaixam, e como mesclar novas versões do
GarlicTransfer.

## Apoie o projeto

O GarlicTransfer Enhanced é gratuito. Se ele salvou seu progresso, você pode
apoiar as pessoas que o tornam possível:

| Quem | O que faz | Apoio |
| --- | --- | --- |
| **Rival960** | GarlicTransfer Enhanced | [Ko-fi](https://ko-fi.com/rival960) |
| **earthonion** | GarlicTransfer, GarlicSaves e a hospedagem dele | [Ko-fi](https://ko-fi.com/earthonion) |
| **GarlicSaves** | Fila de workers voluntários | [Priority Queue](https://garlicsaves.com/donate/priority) (jobs mais rápidos; no app: Configurações → Priority Queue do GarlicSaves) |

Os mesmos links estão em **Configurações → Apoiar o projeto**.

## Créditos

O GarlicTransfer Enhanced existe graças ao GarlicTransfer e às pessoas abaixo.
Cada release também as cita.

- [@earthonion](https://github.com/earthonion): GarlicTransfer, GarlicSaves e a rede de workers voluntários
  ([Ko-fi](https://ko-fi.com/earthonion)). O ícone do app é um redesenho moderno
  do alho do GarlicSaves de
  [garlic-save-companion](https://github.com/earthonion/garlic-save-companion)
  (`build/branding/garlic-enhanced.svg`).
- [@SkillerCMP](https://github.com/SkillerCMP) (Skiller): skins, o layout CMP, o editor de saves e muito mais
  no upstream, além de
  [#71](https://github.com/earthonion/GarlicTransfer/pull/71) no Enhanced
  (Parear / Parear de novo / Esquecer, arquivos do editor fora do AppData).
- **[@jxzvyy](https://github.com/jxzvyy)** (jxz4y): o app de iOS ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)) até a versão 0.4.30 de [jxzvyy/GarlicTransfer-iOS](https://github.com/jxzvyy/GarlicTransfer-iOS) e o guia para mantê-lo; agora mantido por [@Rival99900](https://github.com/Rival99900).
- [@m2k7m](https://github.com/m2k7m): [ReRegion](https://github.com/m2k7m/re-region-web), usado pelo app iOS.
- **nobunaga_ita** (Discord): testa o worker local em um PS5 com jailbreak.
- [@Rival99900](https://github.com/Rival99900): GarlicTransfer Enhanced ([Ko-fi](https://ko-fi.com/rival960)).
- Colaboradores do upstream: [@XingChenwa](https://github.com/XingChenwa), [@tangestani](https://github.com/tangestani), [@YonghaoZhao722](https://github.com/YonghaoZhao722),
  [@alfizari](https://github.com/alfizari), [@ggrande](https://github.com/ggrande), [@aaronepinto](https://github.com/aaronepinto), BawsDeep, [@CarlosMouraJR](https://github.com/CarlosMouraJR), [@Kimi-Arthur](https://github.com/Kimi-Arthur),
  [@owendswang](https://github.com/owendswang), [@meek72911](https://github.com/meek72911) e todos que relataram problemas ou mandaram registros no Discord.
- Pull requests mescladas no Enhanced: [@ggrande](https://github.com/ggrande) ([#5](https://github.com/earthonion/GarlicTransfer/pull/5)), [@aaronepinto](https://github.com/aaronepinto) ([#31](https://github.com/earthonion/GarlicTransfer/pull/31)),
  [@meek72911](https://github.com/meek72911) ([#65](https://github.com/earthonion/GarlicTransfer/pull/65)), [@XingChenwa](https://github.com/XingChenwa) ([#66](https://github.com/earthonion/GarlicTransfer/pull/66)), [@jxzvyy](https://github.com/jxzvyy) ([#70](https://github.com/earthonion/GarlicTransfer/pull/70)),
  [@SkillerCMP](https://github.com/SkillerCMP) ([#71](https://github.com/earthonion/GarlicTransfer/pull/71)), o leitor de inventário do Wilds de
  [#73](https://github.com/earthonion/GarlicTransfer/pull/73).
- Nomes de itens de Monster Hunter Wilds: [RE Engine Save Editor](https://github.com/kvasszn/ree-save-editor) de [@kvasszn](https://github.com/kvasszn).
- Editores de saves: Dark Souls I, II e III, Elden Ring e Nightreign de [@alfizari](https://github.com/alfizari) (Apache-2.0 e MIT), reescritos em `src-tauri/core/src/save_editors/`.
- Dados de títulos de PS4/PS5: [andshrew/PlayStation-Titles](https://github.com/andshrew/PlayStation-Titles) de [@andshrew](https://github.com/andshrew) (MIT).

## Licença

GPL-3.0, como o GarlicTransfer. Veja [LICENSE](../LICENSE). Os dados de títulos
incluídos mantêm a própria licença MIT
([data/PlayStation-Titles-LICENSE.txt](../data/PlayStation-Titles-LICENSE.txt)).
