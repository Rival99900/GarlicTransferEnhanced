const folderPaths = window.transferFolders;
const consoleInfo = window.ConsoleInfo;
const { t: uiText } = window.GarlicI18n;
window.GarlicI18n.setLanguage(new URLSearchParams(location.search).get('language'));
window.GarlicI18n.localizeDocument(document);
const byId = (id) => document.getElementById(id);
let guidedMode = null;
const controls: any = {};
for (const id of [
  'uiLayout', 'uiLanguage', 'proxyUrl', 'proxyTestBtn', 'proxyTestStatus', 'oracleHost', 'interface', 'hardware', 'output', 'metadata', 'assets',
  'useRemoteOracle', 'serverUrl', 'workerKey', 'workerKeyRevision', 'installationId', 'authorizedUser', 'authorizeDeviceBtn', 'deviceAuthStatus', 'deviceAuthFallback', 'deviceAuthUrl', 'deviceAuthCopyBtn', 'deviceAuthCode', 'settingsSave', 'settingsStatus', 'appVersion', 'updateCheckBtn', 'updateOpenBtn', 'updateStatus',
  'firewallHelperBtn', 'firewallStatus',
  'consoleNetwork', 'networkStatus', 'networkProfile', 'networkRefresh', 'networkProperties', 'networkInstructions', 'rememberPairing', 'rememberPairingStatus',
  'addExternalFolderBtn', 'externalUploadControls', 'addExternalSaveBtn', 'addExternalZipBtn', 'exportZipBtn', 'externalTitleId', 'userSelect', 'userSelectLabel', 'uploadSaveSelect', 'uploadSaveSelectLabel', 'confirmUploadBtn', 'sourcePort', 'dataPort', 'discoveryPort', 'uploadDisplayName',
  'localDownloadSession', 'localDownloadSessionStatus', 'localFinishDownloadBtn',
  'downloadBtn', 'downloadSelectedBtn', 'uploadBtn', 'finishBtn', 'cancelBtn', 'powerBtn', 'status', 'entries', 'appEntries', 'profileEntries', 'mediaEntries', 'otherEntries', 'log', 'saveSearch',
  'consoleSelect', 'consoleLocatorRows', 'jbFirmwareLimit', 'transferConsoleHost', 'transferConsoleLabel', 'discoverBtn', 'manualHost', 'manualConnectBtn', 'selectAllEntries', 'entryCount', 'powerModal',
  'pairingModal', 'pairingCancelBtn', 'uploadModal', 'uploadModalCloseBtn', 'authorizationModal', 'authorizationNowBtn', 'authorizationCancelBtn', 'authorizationDescription', 'authorizationFallback', 'authorizationUrl', 'authorizationCopyBtn', 'authorizationCode',
  'importModal', 'importWarning', 'confirmImportBtn', 'cancelImportBtn',
]) controls[id] = byId(id);
let activeTransfer = null;
let accountClosing = false;
let discoveryPending = false;
let manualConnectionPending = false;
let firewallPending = false;
let networkHost = '';
let networkRequest = 0;
let networkChecking = false;
let networkChanging = false;
let networkAdapter = null;
let networkSettingsHost = '';
let networkPropertiesPending = false;
let networkReturnPending = false;
let pairingPreferencePending = false;
let openingDownloadFolder = false;
let consoleScanVersion = 0;
let locatorPairingVersion = 0;
let pairingActionPending = false;
let pairingRefreshPending = false;
let pairingActionVersion = 0;
let settingsSaveVersion = 0;
let workerModeVersion = 0;
let workerModeQueue: Promise<any> = Promise.resolve();
let workerModeUnsaved = false;
let proxyTestPending = false;
let proxyTestVersion = 0;
let firmwareLimitEditVersion = 0;
let locatedConsoles = [];
let selectedJbConsole = null;
let targetIdentityChanged = false;
let consoleLocator = null;
let currentPage = 'console';
let pendingImport = null;
let externalUploadImage = null;
// Files and size of the external save, shown on the Upload page.
let externalUploadInfo = null;
let availableUsers = [];
let availableEntries = [];
let requestedDownloadIds = [];
const downloadedAccountOffers = new Map();
let pendingUploadOptions = null;
let availableUploadEntries = [];
let pendingUploadEntryIds = null;
let pendingUploadUserId = null;
let pendingUploadUserName = null;
let pendingUploadAccountId = null;
let pendingExternalUpload = null;
let browserHost = null;
let pendingBrowserHost = null;
let browserOutput = null;
let pendingBrowserOutput = null;
let dataTransferArmedHost = null;
let browseSessionActive = false;
let browseSessionVersion = 0;
let finishConfirmationPending = false;
let downloadConfirmationPending = false;
let profileRoot = null;
// Function = Theme Actions
window.GarlicUiActions = window.UiActions.create({ onError: error => showStatus(error.message) });
const selectedEntryIds = new Set();
const downloadedEntryIds = new Set();
let currentFileProgress = null;
let fileProgressEnabled = false;
let fileProgressTimer = null;
const downloadProgressRows = new Map();
const cmpLayout = window.CmpSkin.createController(document, {
  remoteSelection: () => [...selectedEntryIds],
  toggleRemote: (ids, checked) => {
    if (accountClosing) return;
    for (const id of ids) { if (checked) selectedEntryIds.add(Number(id)); else selectedEntryIds.delete(Number(id)); }
    updateSelection();
  },
  download: (id) => startDownload([Number(id)]),
  chooseSaves: (id) => { void chooseSaves(Number(id)); },
  openLocation: (id) => openDownloadLocation(id),
  filterChanged: () => updateSelection(),
  localUser: (owner) => {
    const select = byId('localUserSelect');
    select.value = owner; select.dispatchEvent(new Event('change'));
  },
});

// Function = Upload Tree
const uploadTree = window.SaveTreeBridge.upload({
  layout: cmpLayout, select: controls.uploadSaveSelect, title: controls.externalTitleId,
  summary: byId('cmpUploadSummary'), getEntries: () => availableUploadEntries,
  externalInfo: () => externalUploadInfo,
});
function renderCmpUpload() { uploadTree.render(); }
controls.uploadSaveSelect.addEventListener('change', uploadTree.updateSelection);

// Mirror connection settings.
function updateCmpConnection() {
  const selected = controls.consoleSelect.selectedOptions[0];
  byId('cmpTarget').textContent = targetIdentityChanged ? uiText('Choose the OFW console again')
    : selected?.value ? selected.textContent : uiText('Locate a PS5 to begin');
  byId('cmpOracleHost').value = controls.oracleHost.value;
  byId('cmpWorker').checked = controls.useRemoteOracle.checked;
  byId('cmpOracleHost').disabled = accountClosing || controls.useRemoteOracle.checked || Boolean(activeTransfer);
  byId('cmpWorker').disabled = accountClosing;
  if (controls.transferConsoleHost) controls.transferConsoleHost.value = selected?.value || '';
  renderConsoleLocator();
}

// Function = Skin Layout
const skinAppearance = window.SkinAppearance.create(document, window.saveTransfer, (enabled) => {
  if (!cmpLayout.applyLayout(enabled)) return;
  if (!enabled) renderClassicSaveEntries();
  updateSelection(); updateCmpConnection();
  document.dispatchEvent(new Event('cmp-layout-changed'));
});
byId('cmpOracleHost').addEventListener('input', () => setHelperHost(byId('cmpOracleHost').value, true));
controls.oracleHost.addEventListener('input', () => setHelperHost(controls.oracleHost.value));
byId('cmpWorker').addEventListener('change', () => { void saveWorkerMode(byId('cmpWorker').checked); });
byId('cmpConnectionSettings').addEventListener('click', () => showPage('settings'));
byId('cmpViewLog').addEventListener('click', () => byId('logDock').classList.toggle('expanded'));
byId('cmpCryptoNav').addEventListener('click', () => {
  document.querySelector('.nav-item[data-page="library"]').click();
  byId('decryptExternalBtn')?.focus();
});
// Function = External Title
// An external save is uploaded for a PS5 game (PPSA) or a PS4 game (CUSA,
// kept by the PS5 as a PS4 save). The field writes capitals as you type and
// says which one it is.
const EXTERNAL_TITLE = /^(?:PPSA|CUSA)[0-9]{5}$/;
function renderExternalTitleHint() {
  const hint = document.getElementById('externalTitleHint');
  if (!hint) return;
  const value = controls.externalTitleId.value.trim().toUpperCase();
  hint.dataset.state = !value ? '' : EXTERNAL_TITLE.test(value) ? 'ok' : 'bad';
  hint.textContent = !value ? ''
    : /^PPSA[0-9]{5}$/.test(value) ? uiText('PS5 game.')
      : /^CUSA[0-9]{5}$/.test(value) ? uiText('PS4 game: the PS5 keeps it as a PS4 save.')
        : uiText('Enter PPSA or CUSA followed by five digits, for example PPSA12345 or CUSA12345.');
}
controls.externalTitleId.addEventListener('input', () => {
  const field = controls.externalTitleId;
  const cleaned = field.value.toUpperCase().replace(/[^A-Z0-9]/g, '').slice(0, 9);
  if (cleaned !== field.value) {
    const end = field.selectionEnd;
    field.value = cleaned;
    try { field.setSelectionRange(Math.min(end, cleaned.length), Math.min(end, cleaned.length)); } catch {}
  }
  renderExternalTitleHint();
  renderCmpUpload();
});


// Function = Confirmation
async function confirmAction(message) {
  // In-app dialog that follows the skin (app_dialog.js, GarlicTransfer Enhanced).
  if (window.GarlicDialog?.supported()) return window.GarlicDialog.confirm(message);
  if (typeof window.saveTransfer.confirm !== 'function') {
    showStatus(uiText('Confirmation is unavailable. Restart GarlicTransfer and try again.'));
    return false;
  }
  try { return await window.saveTransfer.confirm(message) === true; }
  catch (error) {
    showStatus(uiText`Could not show confirmation: ${error.message}`);
    return false;
  }
}

// Function = Transfer Options
function options() {
  const clientHost = targetIdentityChanged ? '' : controls.consoleSelect.value;
  const hostId = targetIdentityChanged ? '' : controls.consoleSelect.selectedOptions[0]?.dataset.hostId || '';
  const root = profileRoot || controls.output.value.trim() || 'dt_downloads';
  const consoleManifest = /^[0-9a-f]{12}$/i.test(hostId);
  return {
    oracleHost: controls.oracleHost.value.trim(),
    oraclePort: 9022,
    useRemoteOracle: controls.useRemoteOracle.checked,
    serverUrl: controls.serverUrl.value.trim(),
    proxyUrl: controls.proxyUrl.value.trim(),
    workerKey: controls.workerKey.value.trim(),
    workerKeyRevision: 2,
    installationId: controls.installationId.value,
    authorizedUser: controls.authorizedUser.value,
    clientHost,
    hostId,
    profileId: targetIdentityChanged ? '' : controls.consoleSelect.selectedOptions[0]?.dataset.profileId || controls.consoleSelect.selectedOptions[0]?.dataset.hostId || '',
    uiLayout: controls.uiLayout.value,
    systemVersion: targetIdentityChanged ? '' : controls.consoleSelect.selectedOptions[0]?.dataset.firmware || '',
    interface: transferInterface(clientHost),
    hardware: Number(controls.hardware.value || 0),
    output: consoleManifest ? folderPaths.consoleProfilePath(root, hostId) : root,
    profileRoot: root,
    consoleManifest,
    metadata: consoleManifest ? folderPaths.consoleManifestPath(root, hostId) : '',
    assets: folderPaths.joinProfilePath(root, 'Saves'),
    userId: controls.userSelect.value,
    userName: controls.userSelect.selectedOptions[0]?.dataset.name || 'user',
    sourcePort: Number(controls.sourcePort.value || 1004),
    dataPort: Number(controls.dataPort.value || 1005),
    discoveryPort: Number(controls.discoveryPort.value || 1006),
    uploadStopMinutes: window.GarlicEnhancedUi?.uploadStopMinutes?.() ?? 6,
    oracleWaitMinutes: window.GarlicEnhancedUi?.oracleWaitMinutes?.() ?? 30,
    pairWaitMinutes: window.GarlicEnhancedUi?.pairWaitMinutes?.() ?? 5,
    uploadDisplayName: privateName(controls.uploadDisplayName.value.trim()) || 'GarlicTransfer',
    preferIpv6: 'auto',
    rememberPairing: controls.rememberPairing.checked,
    jbFirmwareLimit: controls.jbFirmwareLimit ? controls.jbFirmwareLimit.value.trim() : consoleInfo.DEFAULT_JB_FIRMWARE,
    skipLaunch: dataTransferArmedHost === clientHost,
    skipPower: dataTransferArmedHost === clientHost,
  };
}

// Function = Transfer Manifest
function transferMetadata(current = options()) {
  return current.consoleManifest ? folderPaths.consoleManifestPath(current.profileRoot, current.hostId)
    : current.metadata || folderPaths.metadataPath(current.output, 'metadata.db');
}

// Function = Upload Inventory
async function loadUploadInventory(current) {
  const metadata = transferMetadata(current);
  const inventory = await window.saveTransfer.inventory(current.consoleManifest
    ? current.storage ? { metadata, storage: true } : { metadata, assets: current.assets } : metadata);
  if (accountClosing || pendingUploadOptions !== current || transferStartLocked()) return false;
  inventory.users = mergeBrowseUsers(current, inventory.users || []);
  if (!inventory.users.length) throw new Error('the console profile contains no users');
  if (current.storage && inventory.root) current.storageRoot = inventory.root;
  current.metadata = metadata;
  controls.metadata.value = metadata;
  showUploadConfirmation(inventory);
  return true;
}

function formatFirmware(value) {
  return consoleInfo.formatFirmware(value);
}

// Function = Selected Console
function selectedConsoleInfo() {
  const option = controls.consoleSelect.selectedOptions[0];
  return consoleInfo.normalizeConsole({ host: option?.value, hostId: option?.dataset.hostId,
    profileId: option?.dataset.profileId, firmware: option?.dataset.firmware, type: 'PS5' });
}

// Function = Console Identity
function consoleIdentity(console) {
  return console?.hostId || console?.host || '';
}

// Function = Firmware Identity
function consoleFirmware(console) {
  return String(console?.firmware ?? '').toUpperCase();
}

// Function = Session Reset
function resetConsoleSession(console) {
  dataTransferArmedHost = null;
  const pending = consoleInfo.normalizeConsole({ ...pendingUploadOptions,
    host: pendingUploadOptions?.clientHost, type: 'PS5' });
  if (pending?.host === console.host && consoleIdentity(pending) === consoleIdentity(console)) {
    Object.assign(pendingUploadOptions, { systemVersion: console.firmware || '',
      skipLaunch: false, skipPower: false });
  }
}

// Function = Helper Console
function helperConsole() {
  const host = consoleInfo.canonicalIPv4(controls.oracleHost.value);
  return locatedConsoles.find(console => console.host === host)
    || (selectedJbConsole?.host === host ? selectedJbConsole : host ? { host } : null);
}

// Function = Clear Helper
function clearHelperConsole() {
  selectedJbConsole = null;
  controls.oracleHost.value = '';
  byId('cmpOracleHost').value = '';
}

// Function = Clear Target
function clearTransferConsole() {
  controls.consoleSelect.value = '';
  targetIdentityChanged = false;
  dataTransferArmedHost = null;
  resetUploadUI();
  applyConsoleProfile();
}

// Function = Helper Address
function setHelperHost(host, mirrored = false) {
  if (consoleSelectionLocked()) {
    const previous = mirrored ? controls.oracleHost.value : byId('cmpOracleHost').value;
    controls.oracleHost.value = previous; byId('cmpOracleHost').value = previous;
    return;
  }
  selectedJbConsole = null;
  controls.oracleHost.value = host;
  byId('cmpOracleHost').value = host;
  if (consoleInfo.sameConsole(helperConsole(), selectedConsoleInfo())) clearTransferConsole();
  renderConsoleLocator();
}

// Function = Console Lock
function consoleSelectionLocked() {
  return transferStartLocked() || Boolean(activeTransfer) || browseSessionActive;
}

// Function = Transfer Lock
function transferStartLocked() {
  return accountClosing || networkChanging || downloadConfirmationPending || pairingActionPending;
}

// Function = Console List
function renderConsoleLocator() {
  const limit = consoleInfo.normalizeFirmwareLimit(controls.jbFirmwareLimit?.value ?? consoleInfo.DEFAULT_JB_FIRMWARE);
  if (selectedJbConsole && limit
    && controls.oracleHost.value.trim() === selectedJbConsole.host
    && (selectedJbConsole.type !== 'PS5' || !consoleInfo.firmwareEligible(selectedJbConsole.firmware, limit))) {
    clearHelperConsole();
    consoleLocatorStatus(uiText('The selected JB helper no longer meets the maximum JB firmware. Choose another helper.'));
  }
  const target = selectedConsoleInfo();
  if (consoleInfo.sameConsole(helperConsole(), target)) clearHelperConsole();
  const discoveredTarget = locatedConsoles.find(console => console.host === target?.host);
  const changedIdentity = discoveredTarget && consoleIdentity(discoveredTarget) !== consoleIdentity(target);
  consoleLocator?.render(locatedConsoles, {
    jbHost: controls.oracleHost.value.trim(), targetHost: changedIdentity ? '' : controls.consoleSelect.value,
    firmwareLimit: limit,
  });
  selectNetworkHost(targetIdentityChanged || changedIdentity ? '' : controls.consoleSelect.value);
  updateConsoleLocatorBusy();
}

// Function = Network Message
function networkMessage(message) {
  controls.networkStatus.removeAttribute('data-network-summary');
  controls.networkProfile.hidden = true;
  controls.networkProfile.textContent = '';
  // GarlicTransfer Enhanced: no "Error invoking remote method …" prefix.
  const shown = window.GarlicBackendText ? window.GarlicBackendText.clean(message) : message;
  controls.networkStatus.replaceChildren(document.createTextNode(shown), controls.networkProfile);
  controls.networkStatus.removeAttribute('title');
}

// Function = Network Selection
function selectNetworkHost(host) {
  const available = window.saveTransfer.networkStatusAvailable ?? window.saveTransfer.firewallAvailable;
  if (!available || host === networkHost) return;
  networkHost = host;
  networkAdapter = null;
  networkSettingsHost = '';
  networkReturnPending = false;
  controls.networkInstructions.textContent = '';
  controls.networkProperties.title = uiText('Open Windows Network Connections, then choose your adapter\'s Properties.');
  networkRequest++;
  networkChecking = false;
  networkMessage('');
  if (host) void checkConsoleNetwork();
}

// Function = Transfer Interface
function transferInterface(host) {
  const configured = controls.interface.value.trim();
  if (networkAdapter && host === networkHost && (!configured || configured === 'wlp4s0')) return String(networkAdapter.interfaceIndex);
  return configured;
}

// Function = Network Buttons
function updateNetworkButtons() {
  const mutable = networkAdapter && ['Public', 'Private'].includes(networkAdapter.profile);
  const locked = consoleSelectionLocked() || discoveryPending || manualConnectionPending || firewallPending;
  controls.networkRefresh.disabled = !networkHost || networkChecking || networkChanging || accountClosing;
  controls.networkProperties.hidden = !networkHost;
  controls.networkProperties.disabled = !networkHost || networkChecking || networkChanging || locked
    || typeof window.saveTransfer.openAdapterProperties !== 'function';
  controls.networkProfile.disabled = !mutable || typeof window.saveTransfer.setNetworkProfile !== 'function'
    || controls.networkRefresh.disabled || locked;
  refreshReturnedAdapter();
}

// Function = Standard Adapter Name
function standardAdapterName(name) {
  return /^(?:Wi-Fi|Ethernet)(?: [1-9]\d?)?$/i.test(name);
}

// Function = Network Display
function displayNetworkStatus(adapter) {
  const profile = adapter.profile === 'DomainAuthenticated' ? uiText('Domain') : uiText(adapter.profile || 'Unknown');
  const ipv6 = adapter.ipv6BindingAvailable === false ? uiText('IPv6 unavailable; check Windows adapter settings or repair Windows networking')
      : adapter.ipv6SystemDisabled ? uiText('IPv6 disabled in Windows; the adapter checkbox alone cannot restore it')
        : adapter.ipv6Enabled === false ? uiText('IPv6 off')
          : adapter.linkLocalAddress ? uiText('IPv6 ready') : uiText('IPv6 enabled, no link-local address');
  const target = adapter.profile === 'Public' ? 'Private' : 'Public';
  controls.networkProfile.textContent = profile;
  controls.networkProfile.hidden = false;
  controls.networkProfile.title = ['Public', 'Private'].includes(adapter.profile)
    ? uiText`Change this Windows network to ${target}` : uiText('This network profile is managed by Windows.');
  controls.networkProfile.setAttribute('aria-label', ['Public', 'Private'].includes(adapter.profile)
    ? uiText`Current network profile: ${profile}. Change to ${target}.` : profile);
  const channel = adapter.ipv6Enabled && adapter.ipv6BindingAvailable !== false && !adapter.ipv6SystemDisabled
    && adapter.linkLocalAddress ? uiText('Automatic: IPv6') : uiText('Automatic: IPv4');
  const alias = document.createElement('span');
  alias.textContent = adapter.interfaceAlias;
  alias.toggleAttribute('data-youtube-private', !standardAdapterName(adapter.interfaceAlias));
  controls.networkStatus.replaceChildren(alias, ' · ', controls.networkProfile, ` · ${ipv6} · ${channel}`);
  controls.networkStatus.setAttribute('data-network-summary', '');
  if (adapter.linkLocalAddress) controls.networkStatus.title = adapter.linkLocalAddress;
  controls.networkProperties.title = uiText`Open Windows Network Connections, then right-click ${adapter.interfaceAlias} and choose Properties.`;
}

// Function = Network Status
async function checkConsoleNetwork(profile = '') {
  const changing = Boolean(profile);
  if (!networkHost || (profile && controls.networkProfile.disabled)) return;
  const restoreFocus = Boolean(profile) && document.activeElement === controls.networkProfile;
  const request = ++networkRequest, host = networkHost;
  const adapterBefore = networkAdapter, interfaceIndex = adapterBefore?.interfaceIndex;
  networkChecking = true;
  if (changing) {
    networkChanging = true;
    busy(Boolean(activeTransfer), { keepDialogs: true });
  }
  updateNetworkButtons();
  try {
    if (profile) {
      const explanation = profile === 'Private'
        ? uiText('Private allows network discovery and sharing on this network.')
        : uiText('Public limits network discovery and sharing on this network.');
      const alias = window.YouTubeMode?.enabled && !standardAdapterName(adapterBefore.interfaceAlias)
        ? uiText('Hidden in Privacy mode') : adapterBefore.interfaceAlias;
      if (!await confirmAction(uiText`Change Windows network ${alias} from ${adapterBefore.profile} to ${profile}? ${explanation} Windows will ask for administrator approval.`)
        || request !== networkRequest || networkHost !== host || accountClosing) return;
    }
    networkAdapter = null;
    networkMessage(profile ? uiText('Changing network profile…') : uiText('Checking network…'));
    updateNetworkButtons();
    const adapter = profile ? await window.saveTransfer.setNetworkProfile(host, interfaceIndex, profile)
      : await window.saveTransfer.getNetworkStatus(host);
    if (request !== networkRequest) return;
    networkAdapter = adapter;
    displayNetworkStatus(adapter);
  } catch (error) {
    if (request === networkRequest) networkMessage(profile ? uiText`Could not change network profile: ${error.message}`
      : uiText`Could not check network: ${error.message}`);
  } finally {
    if (request === networkRequest) networkChecking = false;
    if (changing) {
      networkChanging = false;
      busy(Boolean(activeTransfer), { keepDialogs: true });
    }
    updateNetworkButtons();
    if (restoreFocus && !controls.networkProfile.disabled && !controls.networkProfile.closest('[hidden]')) {
      controls.networkProfile.focus({ preventScroll: true });
    }
  }
}
controls.networkRefresh.addEventListener('click', () => { if (!controls.networkRefresh.disabled) void checkConsoleNetwork(); });
// Function = Adapter Settings
async function openAdapterSettings() {
  if (controls.networkProperties.disabled) return;
  const host = networkHost, request = ++networkRequest;
  networkSettingsHost = host;
  networkReturnPending = false;
  networkPropertiesPending = true;
  networkChanging = true;
  busy(Boolean(activeTransfer), { keepDialogs: true });
  updateNetworkButtons();
  try {
    const result = await window.saveTransfer.openAdapterProperties(host, networkAdapter?.interfaceIndex);
    if (request !== networkRequest || host !== networkHost || accountClosing) return;
    networkSettingsHost = host;
    const name = result.interfaceAlias || networkAdapter?.interfaceAlias;
    controls.networkInstructions.textContent = result.opened === 'properties'
      ? uiText('In Windows, check Internet Protocol Version 6 (TCP/IPv6), click OK, then return to GarlicTransfer.')
      : name ? uiText`In Windows Network Connections, right-click ${name} and choose Properties. Check Internet Protocol Version 6 (TCP/IPv6), click OK, then return to GarlicTransfer.`
        : uiText('In Windows Network Connections, right-click the adapter used for your PS5 and choose Properties. Check Internet Protocol Version 6 (TCP/IPv6), click OK, then return to GarlicTransfer.');
  } catch (error) {
    if (request === networkRequest) {
      networkSettingsHost = '';
      networkReturnPending = false;
      controls.networkInstructions.textContent = uiText`Could not open Windows adapter settings: ${error.message}`;
    }
  } finally {
    networkPropertiesPending = false;
    networkChanging = false;
    busy(Boolean(activeTransfer), { keepDialogs: true });
    updateNetworkButtons();
  }
}
controls.networkProperties.addEventListener('click', () => void openAdapterSettings());
// Function = Adapter Return
function refreshReturnedAdapter() {
  if (!networkReturnPending || !networkSettingsHost || networkSettingsHost !== networkHost || networkPropertiesPending || networkChecking
    || consoleSelectionLocked() || discoveryPending || manualConnectionPending || firewallPending) return;
  networkReturnPending = false;
  networkSettingsHost = '';
  void checkConsoleNetwork();
}
window.addEventListener('focus', () => {
  if (!networkSettingsHost || networkSettingsHost !== networkHost) return;
  networkReturnPending = true;
  refreshReturnedAdapter();
});
controls.networkProfile.addEventListener('click', () => {
  if (!controls.networkProfile.disabled) void checkConsoleNetwork(networkAdapter.profile === 'Public' ? 'Private' : 'Public');
});

// Function = Locator Controls
function updateConsoleLocatorBusy() {
  consoleLocator?.setBusy(consoleSelectionLocked() || discoveryPending || manualConnectionPending);
  updateNetworkButtons();
  const locked = transferStartLocked() || Boolean(activeTransfer) || targetIdentityChanged;
  controls.downloadBtn.disabled = locked;
  controls.uploadBtn.disabled = locked;
  controls.confirmUploadBtn.disabled = locked;
}

// Function = Locator Status
function consoleLocatorStatus(message) {
  if (byId('consoleLocatorStatus')) byId('consoleLocatorStatus').textContent = message;
  showStatus(uiText(message));
}

// Function = Console Direction
function updateConsoleDirection() {
  const label = currentPage === 'download' ? uiText('Source PS5') : currentPage === 'upload' ? uiText('Receiving PS5') : uiText('Source/Receiving PS5');
  if (controls.transferConsoleLabel) controls.transferConsoleLabel.textContent = label;
  if (byId('cmpTargetLabel')) byId('cmpTargetLabel').textContent = label;
}

// The selected PS5's name for the transfer history (never its address or ID).
function historyConsoleName() {
  return controls.consoleSelect.selectedOptions[0]?.dataset.consoleName || '';
}

// Function = Console Option
function makeConsoleOption(console) {
  const option = document.createElement('option');
  option.value = console.host;
  option.dataset.hostId = console.hostId || '';
  option.dataset.profileId = console.profileId || console.hostId || '';
  option.dataset.firmware = console.firmware || '';
  option.dataset.consoleName = console.name || 'PS5';
  option.textContent = `${console.name || 'PS5'} — ${console.host} (${formatFirmware(console.firmware)})`;
  return option;
}

// Function = Transfer Console
function selectTransferConsole(console) {
  if (consoleSelectionLocked()) return;
  if (console.type !== 'PS5') return;
  if (consoleInfo.sameConsole(helperConsole(), console)) clearHelperConsole();
  const previous = controls.consoleSelect.selectedOptions[0];
  const previousConsole = selectedConsoleInfo();
  const changed = previous?.value !== console.host || consoleIdentity(previousConsole) !== consoleIdentity(console);
  if (consoleFirmware(previousConsole) !== consoleFirmware(console)) resetConsoleSession(console);
  let option = [...controls.consoleSelect.options].find(candidate => candidate.value === console.host);
  if (!option) { option = makeConsoleOption(console); controls.consoleSelect.appendChild(option); }
  else {
    const replacement = makeConsoleOption(console);
    option.dataset.hostId = replacement.dataset.hostId;
    option.dataset.profileId = changed ? replacement.dataset.profileId
      : previous.dataset.profileId || previous.dataset.hostId || replacement.dataset.profileId;
    option.dataset.firmware = replacement.dataset.firmware;
    option.dataset.consoleName = replacement.dataset.consoleName;
    option.textContent = replacement.textContent;
  }
  controls.consoleSelect.value = console.host;
  targetIdentityChanged = false;
  selectedConsoleMissing = false;
  if (changed) { dataTransferArmedHost = null; resetUploadUI(); applyConsoleProfile(); }
  else { updateSidebarConsole(); updateCmpConnection(); }
}

// Function = Console Discovery
function privateName(name) {
  rememberPrivateNames([name]);
  return name;
}

// Function = Private Names
// Names Privacy mode blurs inside the log and the status lines
// (enhanced/private_text.js, GarlicTransfer Enhanced).
function rememberPrivateNames(list) {
  if (window.GarlicPrivateText?.addNames(list)) window.YouTubeMode?.sync?.(document);
}

function showLocatedConsoles(consoles) {
  rememberPrivateNames(consoles.map(console => console.name));
  const previousOption = controls.consoleSelect.selectedOptions[0];
  const selected = window.YouTubeMode?.cloneOption(previousOption) || previousOption?.cloneNode(true);
  const previous = selectedConsoleInfo();
  const host = controls.consoleSelect.value;
  locatedConsoles = consoles.map(console => ({ ...console, pairing: 'checking' }));
  const foundJb = locatedConsoles.find(console => console.host === selectedJbConsole?.host);
  if (foundJb) selectedJbConsole = foundJb;
  const jbHost = controls.oracleHost.value.trim();
  let identityChanged = false;
  const placeholder = document.createElement('option');
  placeholder.value = ''; placeholder.textContent = uiText('Select an OFW / transfer PS5');
  controls.consoleSelect.replaceChildren(placeholder);
  const seen = new Set();
  for (const console of consoles) {
    if (!console.host || seen.has(console.host)) continue;
    seen.add(console.host);
    if (console.host === host && selected && consoleFirmware(console) !== consoleFirmware(previous)) {
      resetConsoleSession(console);
    }
    if (console.host === host && selected
      && consoleIdentity(console) !== consoleIdentity(previous)) {
      controls.consoleSelect.appendChild(selected); identityChanged = true;
    } else {
      const option = makeConsoleOption(console);
      if (console.host === host && selected) option.dataset.profileId = selected.dataset.profileId || selected.dataset.hostId;
      controls.consoleSelect.appendChild(option);
    }
  }
  if (host && !seen.has(host) && selected) controls.consoleSelect.appendChild(selected);
  controls.consoleSelect.value = host;
  targetIdentityChanged = identityChanged || (targetIdentityChanged && !seen.has(host));
  selectedConsoleMissing = Boolean(host) && !seen.has(host);
  updateSidebarConsole(); updateCmpConnection();
  void refreshLocatorPairing();
  return [identityChanged ? uiText('The selected IP now reports a different console. Choose its OFW option to switch profiles.') : '',
    jbHost && !controls.oracleHost.value.trim() ? uiText('The JB helper no longer meets the maximum firmware; choose another helper.') : '']
    .filter(Boolean).join(' ');
}

// Function = Locator Pairing
// Used by Settings → Forget saved pairings (enhanced/ui.js).
window.refreshPairingStatus = () => refreshLocatorPairing();

async function refreshLocatorPairing() {
  if (pairingActionPending) { pairingRefreshPending = true; return; }
  pairingRefreshPending = false;
  const version = ++locatorPairingVersion;
  const snapshot = locatedConsoles;
  const eligible = snapshot.filter(console => console.type === 'PS5' && console.hostId && console.firmware && window.saveTransfer.pairingAvailable);
  const eligibleSet = new Set(eligible);
  const identities = eligible.map(console => ({ hostId: console.hostId, systemVersion: console.firmware }));
  for (const console of snapshot) {
    console.pairing = eligibleSet.has(console) ? 'checking' : 'unknown';
    consoleLocator?.updatePairing(console.host, console.pairing);
  }
  let results;
  try {
    if (typeof window.saveTransfer.pairingInfos === 'function') results = identities.length ? await window.saveTransfer.pairingInfos(identities) : [];
    else results = await Promise.all(identities.map(async identity => {
      try {
        return typeof window.saveTransfer.pairingInfo === 'function'
          ? await window.saveTransfer.pairingInfo(identity)
          : { status: await window.saveTransfer.pairingStatus(identity) ? 'paired' : 'unpaired' };
      } catch { return { status: 'unknown' }; }
    }));
  } catch { results = []; }
  if (version !== locatorPairingVersion || locatedConsoles !== snapshot) return;
  for (const [index, console] of eligible.entries()) {
    const state = results?.[index]?.status;
    console.pairing = ['paired', 'previous', 'unpaired', 'unknown'].includes(state) ? state : 'unknown';
    consoleLocator?.updatePairing(console.host, console.pairing);
  }
  guidedMode?.render();
}

// Function = Console Roles
consoleLocator = controls.consoleLocatorRows && window.ConsoleLocator?.create(document, controls.consoleLocatorRows, {
  isBusy: consoleSelectionLocked,
  pairingAvailable: Boolean(window.saveTransfer.pairingAvailable),
  onPair: console => { void pairLocatedConsole(console); },
  onForget: console => { void forgetLocatedConsole(console); },
  onLabel: console => { void editConsoleLabel(console); },
  onSelect: (role, console) => {
    if (consoleSelectionLocked() || discoveryPending || manualConnectionPending) return;
    if (role === 'jb') {
      if (!consoleInfo.firmwareEligible(console.firmware, options().jbFirmwareLimit)) return;
      if (consoleInfo.sameConsole(console, selectedConsoleInfo())) clearTransferConsole();
      selectedJbConsole = console;
      controls.oracleHost.value = console.host;
      byId('cmpOracleHost').value = console.host;
      renderConsoleLocator();
    } else if (role === 'ofw') selectTransferConsole(console);
  },
});
controls.jbFirmwareLimit?.addEventListener('input', () => {
  firmwareLimitEditVersion++;
  renderConsoleLocator();
});

// Function = Console Labels
// GarlicTransfer Enhanced: your own name and color for each PS5
// (enhanced/console_labels.js).
function labelConsoles(consoles) {
  const labels = window.GarlicConsoleLabels;
  if (!labels) return consoles;
  let stored: any = {};
  try { stored = labels.load(window.localStorage); } catch {}
  return labels.apply(consoles, stored);
}
async function editConsoleLabel(console) {
  const dialog = byId('consoleLabelDialog');
  const labels = window.GarlicConsoleLabels;
  if (!dialog || !labels || dialog.open || !console?.hostId) return;
  const original = console.originalName || console.name;
  const current = labels.load(window.localStorage)[String(console.hostId).toUpperCase()] || {};
  byId('consoleLabelOriginal').textContent = uiText`Name on the PS5: ${original}`;
  byId('consoleLabelName').value = current.name || '';
  byId('consoleLabelName').placeholder = original;
  for (const input of dialog.querySelectorAll('input[name="consoleLabelColor"]')) input.checked = input.value === (current.color || '');
  dialog.returnValue = '';
  dialog.showModal();
  byId('consoleLabelName').focus();
  const answer = await new Promise(resolve => dialog.addEventListener('close', () => resolve(dialog.returnValue), { once: true }));
  if (answer !== 'save' && answer !== 'reset') return;
  const color = dialog.querySelector('input[name="consoleLabelColor"]:checked')?.value || '';
  try {
    labels.set(window.localStorage, console.hostId, answer === 'reset' ? {} : { name: byId('consoleLabelName').value, color });
  } catch (error) {
    consoleLocatorStatus(error.message);
    return;
  }
  // Show the new name everywhere at once: locator, PS5 list, sidebar.
  const relabeled = labelConsoles(locatedConsoles);
  for (const item of relabeled) {
    const option = [...controls.consoleSelect.options].find(candidate => candidate.value === item.host);
    if (!option) continue;
    const fresh = makeConsoleOption(item);
    option.dataset.consoleName = fresh.dataset.consoleName;
    option.textContent = fresh.textContent;
  }
  locatedConsoles = relabeled;
  rememberPrivateNames(relabeled.map(item => item.name));
  renderConsoleLocator();
  updateSidebarConsole();
}

// Build profile path.
function profilePath(root, child) {
  return folderPaths.joinProfilePath(root, child);
}

// GarlicTransfer Enhanced: Browse and Back Up All need a PS5. Without one
// they stay disabled and the "No PS5 selected yet" note says where to go.
function syncDownloadButtons(disabled = Boolean(activeTransfer) || transferStartLocked()) {
  const off = disabled || targetIdentityChanged || !controls.consoleSelect.value;
  controls.downloadBtn.disabled = off;
  const backupAll = document.getElementById('backupAllBtn');
  if (backupAll) backupAll.disabled = off;
}

function updateSidebarConsole() {
  syncDownloadButtons();
  const selected = controls.consoleSelect.selectedOptions[0];
  const chosen = Boolean(selected?.value) && !targetIdentityChanged;
  const missing = chosen && selectedConsoleMissing;
  const connected = chosen && !missing;
  const badge = byId('sidebarConsole');
  if (badge) {
    badge.classList.toggle('connected', connected);
    badge.classList.toggle('missing', missing);
    byId('sidebarConsoleName').textContent = chosen
      ? selected.textContent.split(' — ')[0].trim()
      : targetIdentityChanged ? uiText('Choose OFW again') : uiText('Not connected');
    const located = chosen ? locatedConsoles.find(item => item.host === selected.value) : null;
    if (located?.color) badge.style.setProperty('--console-color', located.color);
    else badge.style.removeProperty('--console-color');
    badge.classList.toggle('has-console-color', Boolean(located?.color));
    byId('sidebarConsoleDetail').textContent = missing
      ? uiText('Not found: turned off or restarting')
      : connected ? selected.value
        : targetIdentityChanged ? uiText('Console identity changed') : uiText('Discover a PS5 to begin');
  }
}

// Function = Console Presence
// GarlicTransfer Enhanced: after a transfer, and every 30 seconds while
// nothing runs, look for the PS5 again without touching the status line. The
// console list, the pairing state and the sidebar then follow the PS5 when it
// restarts, turns off or comes back, and pairing works again right away.
let selectedConsoleMissing = false, presenceRunning = false, presenceReportPending = false;
const PRESENCE_INTERVAL_MS = 30000;
// A PS5 in rest mode, or a PC busy with a save job, can miss one discovery
// reply: the PS5 counts as gone after two misses in a row. When it keeps
// going and coming back, the repeats go to the technical details.
const PRESENCE_MISSES = 2, PRESENCE_QUIET_MS = 10 * 60 * 1000;
// A "back" line is only hidden when the "not answering" line before it was
// hidden too: whoever saw the orange line always sees the green one.
let presenceMisses = 0, presenceLoggedAt = 0, presenceMissingTechnical = false;
function presenceLogTechnical(now = Date.now()) {
  const repeated = presenceLoggedAt && now - presenceLoggedAt < PRESENCE_QUIET_MS;
  presenceLoggedAt = now;
  return Boolean(repeated);
}
function consoleSignature(consoles) {
  return consoles.map(console => `${console.host}|${console.hostId}|${console.firmware}`).sort().join(',');
}
async function refreshConsolePresence() {
  if (presenceRunning || document.hidden || consoleSelectionLocked() || discoveryPending || manualConnectionPending
    || networkChecking || !controls.consoleSelect.value) return;
  presenceRunning = true;
  const request = ++consoleScanVersion;
  try {
    const consoles = labelConsoles(consoleInfo.normalizeConsoles(await window.saveTransfer.discover(options())));
    if (request !== consoleScanVersion || consoleSelectionLocked() || discoveryPending || manualConnectionPending) return;
    const host = controls.consoleSelect.value;
    const notFound = Boolean(host) && !consoles.some(console => console.host === host);
    presenceMisses = notFound ? presenceMisses + 1 : 0;
    const wasMissing = selectedConsoleMissing;
    const missing = notFound && (wasMissing || presenceMisses >= PRESENCE_MISSES);
    // A single miss changes nothing yet (the list keeps the PS5 too); a
    // pending report waits for the next look.
    if (notFound && !missing) return;
    const changed = consoleSignature(consoles) !== consoleSignature(locatedConsoles);
    selectedConsoleMissing = missing;
    if (changed) showLocatedConsoles(consoles);
    else if (wasMissing && !missing) void refreshLocatorPairing();
    updateSidebarConsole();
    if (!missing) setTimeout(maybeAutoBackup, 0);
    if (wasMissing !== missing) {
      const repeated = presenceLogTechnical();
      const technical = missing ? !presenceReportPending && repeated : presenceMissingTechnical;
      if (missing) presenceMissingTechnical = technical;
      window.GarlicActivityLog?.appendStep(controls.log, missing
        ? { raw: `PS5 ${host} not found.`, text: uiText`The PS5 (${host}) is not answering: it is turned off, restarting or offline.`, level: 'warning', technical }
        : { raw: `PS5 ${host} found again.`, text: uiText`The PS5 (${host}) is back. You can pair it or start a transfer.`, level: 'success', technical });
    } else if (presenceReportPending) {
      // After a failed transfer, always say where the PS5 stands.
      window.GarlicActivityLog?.appendStep(controls.log, missing
        ? { raw: `PS5 ${host} not found.`, text: uiText`The PS5 (${host}) is not answering: it is turned off, restarting or offline.`, level: 'warning' }
        : { raw: `PS5 ${host} still answers.`, text: uiText`The PS5 (${host}) still answers. Once it is back on its home screen, you can start again.`, level: 'info' });
    }
    presenceReportPending = false;
  } catch {
    // Discovery errors stay silent here; "Find PlayStations" reports them.
  } finally {
    presenceRunning = false;
  }
}
// After a transfer the PS5 often restarts: look again a few times.
function refreshConsolePresenceSoon({ report = false }: any = {}) {
  if (!window.garlicApp) return;
  if (report) presenceReportPending = true;
  for (const delay of [5000, 15000, 30000, 45000, 75000, 120000]) setTimeout(() => void refreshConsolePresence(), delay);
}
// Only in the app: a repeating timer would keep the jsdom tests running.
if (window.garlicApp) setInterval(() => void refreshConsolePresence(), PRESENCE_INTERVAL_MS);

function applyConsoleProfile() {
  if (consoleInfo.sameConsole(helperConsole(), selectedConsoleInfo())) clearHelperConsole();
  const root = profileRoot || 'dt_downloads';
  const selected = controls.consoleSelect.selectedOptions[0];
  const identity = selected?.dataset.profileId || selected?.dataset.hostId || selected?.value || 'default';
  const profile = identity.replace(/[^A-Za-z0-9_.-]/g, '_');
  clearDownloadBrowser(); cmpLayout.reset();
  controls.output.value = /^[0-9a-f]{12}$/i.test(selected?.dataset.hostId || '')
    ? folderPaths.consoleProfilePath(root, selected.dataset.hostId) : profilePath(root, profile);
  controls.assets.value = controls.output.value;
  controls.metadata.value = '';
  updateSidebarConsole();
  updateCmpConnection();
}

function saveEntriesMatchingSearch() {
  return availableEntries.filter((entry) => entry.kind === 'save' && window.DownloadSearch.matches(entry, controls.saveSearch.value, availableUsers));
}

function updateSelection() {
  const locked = transferStartLocked() || Boolean(activeTransfer);
  const count = selectedEntryIds.size;
  const visible = cmpLayout.active ? cmpLayout.visibleRemoteEntries() : saveEntriesMatchingSearch();
  const visibleSelected = visible.filter((entry) => selectedEntryIds.has(entry.id)).length;
  controls.entryCount.textContent = cmpLayout.active ? uiText`${count} entries selected · ${visible.length} visible` : count
    ? uiText`${count} of ${availableEntries.length} save(s) selected`
    : uiText`${availableEntries.length} save(s); none selected`;
  controls.selectAllEntries.checked = visibleSelected > 0 && visibleSelected === visible.length;
  controls.selectAllEntries.indeterminate = visibleSelected > 0 && visibleSelected < visible.length;
  controls.selectAllEntries.disabled = locked || !visible.length;
  controls.downloadSelectedBtn.disabled = locked || count === 0;
  const compare = document.getElementById('compareLibraryBtn');
  if (compare) compare.disabled = locked || !availableEntries.some(entry => entry.kind === 'save');
  updateDownloadSessionControls();
  for (const checkbox of document.querySelectorAll('.entry-check')) checkbox.disabled = locked;
  for (const button of document.querySelectorAll('.row-download')) button.disabled = locked;
  for (const button of document.querySelectorAll('.row-open-location')) button.disabled = locked || openingDownloadFolder;
  cmpLayout.syncSelection();
}

// Function = Download Session Controls
function updateDownloadSessionControls() {
  controls.finishBtn.hidden = !browseSessionActive || Boolean(activeTransfer);
  controls.finishBtn.disabled = accountClosing || Boolean(activeTransfer) || finishConfirmationPending || downloadConfirmationPending;
  const session = browseSessionActive || ['browse', 'download', 'finish'].includes(activeTransfer);
  controls.localDownloadSession.hidden = !session;
  controls.localFinishDownloadBtn.disabled = !browseSessionActive || Boolean(activeTransfer) || accountClosing || finishConfirmationPending || downloadConfirmationPending;
  if (!session) return;
  const message = activeTransfer === 'browse'
    ? uiText('Connecting to the PS5 download session. Please wait.')
    : activeTransfer === 'finish'
    ? uiText('Finishing the download session. The console will reboot.')
    : activeTransfer
    ? uiText('A transfer is still running. Wait for it to finish before closing the download session.')
    : uiText('The PS5 download session is still open. Finish it to use local save actions. The console will reboot.');
  if (controls.localDownloadSessionStatus.textContent !== message) controls.localDownloadSessionStatus.textContent = message;
}

// Function = App Closing
function setAccountClosing(value) {
  accountClosing = Boolean(value);
  busy(Boolean(activeTransfer), { keepDialogs: true });
}

let transferWasBusy = false;
function busy(value, { keepDialogs = false }: any = {}) {
  const disabled = Boolean(value) || transferStartLocked();
  // A new transfer starts: earlier "the PS5 closed the connection" context ends.
  if (disabled && !transferWasBusy && activeTransfer) window.GarlicActivityLog?.setContext({ closing: '' });
  transferWasBusy = disabled;
  if (disabled) consoleScanVersion++;
  cmpLayout.setBusy(disabled);
  updateCmpConnection();
  syncDownloadButtons(disabled);
  controls.uploadBtn.disabled = disabled || targetIdentityChanged;
  controls.addExternalSaveBtn.disabled = disabled;
  controls.addExternalFolderBtn.disabled = disabled;
  controls.addExternalZipBtn.disabled = disabled;
  controls.exportZipBtn.disabled = disabled;
  controls.externalTitleId.disabled = disabled;
  controls.confirmImportBtn.disabled = disabled;
  controls.confirmUploadBtn.disabled = disabled || targetIdentityChanged;
  controls.userSelect.disabled = disabled;
  const refreshUsers = byId('refreshUploadUsersBtn');
  if (refreshUsers) refreshUsers.disabled = disabled || targetIdentityChanged;
  controls.uploadSaveSelect.disabled = disabled;
  controls.powerBtn.disabled = accountClosing;
  controls.cancelBtn.disabled = !value;
  controls.consoleSelect.disabled = disabled || browseSessionActive;
  controls.discoverBtn.disabled = disabled || browseSessionActive || discoveryPending;
  controls.manualConnectBtn.disabled = disabled || browseSessionActive || manualConnectionPending;
  if (controls.jbFirmwareLimit) controls.jbFirmwareLimit.disabled = disabled || browseSessionActive;
  controls.settingsSave.disabled = accountClosing || deviceAuthorizationPending;
  controls.proxyTestBtn.disabled = accountClosing || proxyTestPending;
  controls.rememberPairing.disabled = accountClosing || pairingPreferencePending;
  controls.firewallHelperBtn.disabled = accountClosing || firewallPending || networkChanging;
  for (const button of document.querySelectorAll('[data-action="output"], [data-action="metadata"], [data-action="assets"]')) button.disabled = accountClosing;
  if (!value && !keepDialogs) {
    hidePowerModal();
    hideUploadModal();
  }
  updateSelection();
  document.dispatchEvent(new Event('transfer-state-changed'));
  document.dispatchEvent(new CustomEvent('garlic-ui-busy', { detail: { busy: disabled } }));
}

function showStatus(message) {
  // IPC errors read "Error invoking remote method '…': Error: …"; show only
  // the translated reason (backend_text.js, GarlicTransfer Enhanced).
  controls.status.textContent = window.GarlicBackendText ? window.GarlicBackendText.clean(message) : message;
}

// Function = Log Line
function appendLog(message) {
  // Readable entries (activity_log.js, GarlicTransfer Enhanced).
  if (window.GarlicActivityLog) {
    window.GarlicActivityLog.append(controls.log, message);
    return;
  }
  controls.log.appendChild(document.createTextNode(`${message}\n`));
  controls.log.scrollTop = controls.log.scrollHeight;
}

// Function = Remaining Time
function fileRemainingTime(seconds) {
  const hours = Math.floor(seconds / 3600), minutes = Math.floor(seconds % 3600 / 60), remainder = seconds % 60;
  return `${hours ? `${hours}h ` : ''}${hours || minutes ? `${minutes}m ` : ''}${remainder}s`;
}

// Function = Transfer Speed
function fileTransferSpeed(bytesPerSecond) {
  if (bytesPerSecond < 1) return '<1 B/s';
  if (window.GarlicSize) return window.GarlicSize.format(bytesPerSecond, { perSecond: true });
  const units = ['B/s', 'KiB/s', 'MiB/s', 'GiB/s'];
  let value = bytesPerSecond, unit = 0;
  while (value >= 1024 && unit < units.length - 1) { value /= 1024; unit++; }
  return `${value.toLocaleString('en-US', { minimumFractionDigits: unit ? 1 : 0, maximumFractionDigits: unit ? 1 : 0 })} ${units[unit]}`;
}

// Function = Progress Row
function renderFileProgress(progress, ending = '') {
  const log = controls.log, top = log.scrollTop;
  const follow = log.scrollHeight - top - log.clientHeight <= 8;
  const received = progress.received.toLocaleString('en-US');
  const total = progress.total.toLocaleString('en-US');
  const percent = progress.total ? (progress.received / progress.total * 100).toFixed(1) : progress.complete ? '100.0' : '0.0';
  const speed = progress.bytesPerSecond ? `${fileTransferSpeed(progress.bytesPerSecond)} · ` : '';
  const estimate = progress.waiting ? uiText('Waiting for data…')
    : `${speed}${progress.etaSeconds ? uiText`~${fileRemainingTime(progress.etaSeconds)} remaining` : uiText('Estimating time…')}`;
  const state = progress.complete ? uiText('Saved') : ending ? uiText(ending) : estimate;
  progress.node.data = `[progress] ${progress.path}: ${received} / ${total} bytes (${percent}%) · ${state}\n`;
  progress.syncRaw?.();
  log.scrollTop = follow ? log.scrollHeight : top;
}

// Function = End File Progress
function endFileProgress(ending = 'Interrupted') {
  clearTimeout(fileProgressTimer);
  fileProgressTimer = null;
  if (currentFileProgress && !currentFileProgress.complete) renderFileProgress(currentFileProgress, ending);
  currentFileProgress = null;
  fileProgressEnabled = false;
  downloadProgressRows.clear();
}

// Function = File Progress
function updateFileProgress(event) {
  if (accountClosing || !fileProgressEnabled || activeTransfer !== 'download' || !Number.isSafeInteger(event.entryId) || event.entryId < 0
      || typeof event.path !== 'string' || !event.path || /[\r\n\0]/.test(event.path)
      || !Number.isSafeInteger(event.received) || !Number.isSafeInteger(event.total)
      || event.received < 0 || event.total < 0 || event.received > event.total
      || typeof event.complete !== 'boolean' || (event.complete && event.received !== event.total)
      || (requestedDownloadIds.length && !requestedDownloadIds.some(id => String(id) === String(event.entryId)))) return;
  const key = `${event.entryId}:${event.path}`;
  let progress = downloadProgressRows.get(key);
  if (progress && (progress !== currentFileProgress || progress.complete || event.total !== progress.total
      || event.received < progress.received)) return;
  if (!progress) {
    if (currentFileProgress && !currentFileProgress.complete) renderFileProgress(currentFileProgress, 'Interrupted');
    const row = window.GarlicActivityLog?.progressNode(controls.log);
    progress = { ...event, node: row ? row.node : document.createTextNode(''), syncRaw: row?.update };
    if (!row) controls.log.appendChild(progress.node);
    downloadProgressRows.set(key, progress);
    currentFileProgress = progress;
  } else {
    progress.received = event.received;
    progress.complete = event.complete;
  }
  progress.etaSeconds = Number.isSafeInteger(event.etaSeconds) && event.etaSeconds > 0 ? event.etaSeconds : null;
  progress.bytesPerSecond = Number.isFinite(event.bytesPerSecond) && event.bytesPerSecond > 0
    && event.bytesPerSecond <= Number.MAX_SAFE_INTEGER ? event.bytesPerSecond : null;
  progress.waiting = false;
  renderFileProgress(progress);
  clearTimeout(fileProgressTimer);
  fileProgressTimer = progress.complete ? null : setTimeout(() => {
    if (accountClosing || !fileProgressEnabled || currentFileProgress !== progress) return;
    progress.waiting = true;
    renderFileProgress(progress);
  }, 10000);
}

function showPowerModal() {
  if (!controls.powerModal.open) controls.powerModal.showModal();
}

function hidePowerModal() {
  if (controls.powerModal.open) controls.powerModal.close();
}

function showPairingModal() {
  if (controls.pairingModal.open) return;
  controls.pairingCancelBtn.disabled = false;
  controls.pairingModal.showModal();
}

function hidePairingModal() {
  if (controls.pairingModal.open) controls.pairingModal.close();
}

function showUploadModal() {
  if (!controls.uploadModal.open) controls.uploadModal.showModal();
}

function hideUploadModal() {
  if (controls.uploadModal.open) controls.uploadModal.close();
}

function resetUploadUI() {
  pendingUploadOptions = null;
  availableUploadEntries = [];
  pendingUploadEntryIds = null;
  pendingUploadUserId = null;
  pendingUploadUserName = null;
  pendingUploadAccountId = null;
  pendingExternalUpload = null;
  externalUploadImage = null;
  externalUploadInfo = null;
  controls.externalUploadControls.hidden = true;
  dataTransferArmedHost = null;
  hideUploadModal();
  controls.confirmUploadBtn.hidden = true;
  byId('uploadQueueLabel').hidden = true;
  controls.userSelectLabel.hidden = true;
  controls.uploadSaveSelectLabel.hidden = true;
  byId('uploadUsersOutdated').hidden = true;
}

function hideImportModal() {
  if (controls.importModal.open) controls.importModal.close();
  pendingImport = null;
}

async function chooseImportReplacement(entry, file) {
  if (accountClosing || activeTransfer || browseSessionActive) return;
  const source = await window.saveTransfer.chooseExternalSave();
  if (accountClosing || !source) return;
  const local = entry.localSource === 'pc' || entry.localSource === 'localfolder';
  pendingImport = { assets: options().assets,
    ...(local ? { localSource: entry.localSource, storageRoot: entry.storageRoot } : {}),
    entryId: entry.id, filename: file.file, source };
  controls.importWarning.textContent = local
    ? uiText`This will replace ${file.file}. A backup will be kept before replacement. Continue?`
    : uiText`This will replace ${file.file}. Make sure you have backed it up. Are you sure you want to do this?`;
  if (!controls.importModal.open) controls.importModal.showModal();
}

controls.confirmImportBtn.addEventListener('click', async () => {
  if (accountClosing || !pendingImport) return;
  const replacement = pendingImport;
  pendingImport = null;
  if (controls.importModal.open) controls.importModal.close();
  activeTransfer = 'local';
  logSection('local');
  busy(true);
  try {
    await window.saveTransfer.importLocalSave(replacement);
    showStatus(replacement.localSource === 'pc' || replacement.localSource === 'localfolder'
      ? uiText`Replaced ${replacement.filename}. A backup is available.` : uiText`Replaced ${replacement.filename} and refreshed its upload metadata.`);
    document.dispatchEvent(new CustomEvent('local-save-replaced', { detail: replacement }));
  } catch (error) {
    showStatus(uiText`Could not replace ${replacement.filename}: ${error.message}`);
  } finally {
    activeTransfer = null;
    busy(false);
  }
});
controls.cancelImportBtn.addEventListener('click', hideImportModal);

function renderEntryTable(container, entries, emptyText) {
  container.replaceChildren();
  if (!entries.length) {
    container.innerHTML = `<tr><td colspan="5" class="empty">${emptyText}</td></tr>`;
    return;
  }
  const userNames = new Map(availableUsers.map((user) => [user.id.toLowerCase(), user.name]));
  for (const entry of entries) {
    const row = document.createElement('tr');

    const selectCell = document.createElement('td');
    const checkbox = document.createElement('input');
    checkbox.type = 'checkbox';
    checkbox.className = 'entry-check';
    checkbox.checked = selectedEntryIds.has(entry.id);
    checkbox.setAttribute('aria-label', uiText`Select ${entry.name || entry.title}`);
    checkbox.addEventListener('change', () => {
      if (checkbox.checked) selectedEntryIds.add(entry.id);
      else selectedEntryIds.delete(entry.id);
      updateSelection();
    });
    selectCell.appendChild(checkbox);
    row.appendChild(selectCell);

    const titleCell = document.createElement('td');
    const name = document.createElement('span');
    name.className = 'title-name';
    name.textContent = entry.name || uiText('Unknown title');
    const titleId = document.createElement('span');
    titleId.className = 'title-id';
    titleId.textContent = uiText`${entry.title} · ${entry.kind || 'save'} · entry ${entry.id}`;
    titleCell.append(name);
    if (downloadedEntryIds.has(entry.id)) titleCell.appendChild(window.CmpSkin.createLocalCopyIndicator(document));
    titleCell.appendChild(titleId);
    row.appendChild(titleCell);

    const ownerCell = document.createElement('td');
    const ownerName = userNames.get(String(entry.owner).toLowerCase());
    ownerCell.textContent = ownerName ? `${ownerName} (${entry.owner})` : entry.owner;
    row.appendChild(ownerCell);

    const sizeCell = document.createElement('td');
    sizeCell.textContent = (entry.size / 0x100000).toFixed(1);
    row.appendChild(sizeCell);

    const actionCell = document.createElement('td');
    const download = document.createElement('button');
    download.type = 'button';
    download.className = 'row-download';
    download.textContent = downloadedEntryIds.has(entry.id) ? uiText('Download again') : uiText('Download');
    download.addEventListener('click', () => startDownload([entry.id]));
    const actions = document.createElement('div');
    actions.className = 'entry-actions';
    actions.appendChild(download);
    if ((entry.kind || 'save') === 'save') {
      const choose = document.createElement('button');
      choose.type = 'button';
      choose.className = 'row-download row-choose';
      choose.textContent = uiText('Choose saves…');
      choose.addEventListener('click', () => { void chooseSaves(entry.id); });
      actions.appendChild(choose);
    }
    actionCell.appendChild(actions);
    if (downloadedEntryIds.has(entry.id)) {
      const openLocation = document.createElement('button');
      openLocation.type = 'button';
      openLocation.className = 'row-open-location';
      openLocation.textContent = uiText('Open file location');
      openLocation.addEventListener('click', () => openDownloadLocation(entry.id));
      actions.appendChild(openLocation);
    }
    row.appendChild(actionCell);
    container.appendChild(row);
  }
}

// Function = Classic Save List
function renderClassicSaveEntries() {
  renderEntryTable(controls.entries, saveEntriesMatchingSearch(), 'No save entries match your search.');
}

// Function = Inventory List
function renderEntries() {
  cmpLayout.setRemote(saveEntriesMatchingSearch().map(entry => ({ ...entry, downloaded: downloadedEntryIds.has(entry.id) })), availableUsers);
  const others = availableEntries.filter((entry) => entry.kind !== 'save');
  if (!cmpLayout.active) renderClassicSaveEntries();
  byId('otherBlock').hidden = !others.length;
  for (const [kind, block, control] of [
    ['app', 'appBlock', controls.appEntries],
    ['profile', 'profileBlock', controls.profileEntries],
    ['media', 'mediaBlock', controls.mediaEntries],
    ['other', 'miscBlock', controls.otherEntries],
  ]) {
    const entries = others.filter((entry) => entry.kind === kind);
    byId(block).hidden = !entries.length;
    renderEntryTable(control, entries, `No ${kind} entries were found.`);
  }
  updateSelection();
}
controls.saveSearch.addEventListener('input', renderEntries);

// Function = Clear Browser
function clearDownloadBrowser() {
  endFileProgress();
  availableEntries = [];
  availableUsers = [];
  requestedDownloadIds = [];
  selectedEntryIds.clear();
  downloadedEntryIds.clear();
  browserHost = null;
  browserOutput = null;
  pendingBrowserHost = null;
  pendingBrowserOutput = null;
  controls.saveSearch.value = '';
  byId('saveBrowser').hidden = true;
  cmpLayout.resetRemote();
  renderClassicSaveEntries();
  renderEntries();
}

// Function = Refresh Storage
function refreshDownloadedStorage() {
  document.dispatchEvent(new Event('save-storage-updated'));
}

// Function = Download Accounts
function captureDownloadedAccounts(event) {
  const ids = new Set((Array.isArray(event.entryIds) ? event.entryIds : requestedDownloadIds).map(String));
  const users = Array.isArray(event.users) ? event.users : availableUsers;
  for (const entry of availableEntries) {
    if (entry.kind !== 'save' || !ids.has(String(entry.id))) continue;
    const user = users.find(item => String(item.id).toLowerCase() === String(entry.owner).toLowerCase());
    const id = String(user?.accountId || '').trim().toLowerCase();
    if (!/^[0-9a-f]{16}$/.test(id) || /^0+$/.test(id)) continue;
    downloadedAccountOffers.set(id, { id, name: typeof user.name === 'string' ? user.name : '' });
  }
}

// Function = Offer Download Accounts
function offerDownloadedAccounts() {
  const accounts = [...downloadedAccountOffers.values()];
  downloadedAccountOffers.clear();
  if (accounts.length) document.dispatchEvent(new CustomEvent('download-accounts-ready', { detail: accounts }));
}

async function browseSaves(forUpload = false, guidedOptions = null) {
  if (transferStartLocked()) return false;
  if (!forUpload && browseSessionActive) {
    showStatus(uiText('The download session is already open. Select saves from the browser.'));
    return false;
  }
  const current = guidedOptions || options();
  if (!current.clientHost) {
    showStatus(uiText('Discover and select a console first.'));
    return false;
  }
  downloadedAccountOffers.clear();
  clearDownloadBrowser();
  pendingBrowserHost = current.clientHost;
  pendingBrowserOutput = current.output;
  activeTransfer = forUpload ? 'upload-metadata' : 'browse';
  logSection(activeTransfer);
  busy(true);
  showStatus(uiText('Step 1/3: downloading the console save list.'));
  if (!forUpload) {
    byId('saveBrowser').hidden = true;
    if (!cmpLayout.active) controls.entries.innerHTML = '<tr><td colspan="5" class="empty">Downloading metadata…</td></tr>';
  }
  try {
    await window.saveTransfer.download({
      ...current,
      historyConsole: historyConsoleName(),
      metadataOnly: forUpload,
      waitForSelection: !forUpload,
      entryIds: [],
    });
    return true;
  } catch (error) {
    showStatus(uiText`Could not browse saves: ${error.message}`);
    activeTransfer = null;
    clearDownloadBrowser();
    busy(false);
    return false;
  }
}

// Function = Choose Saves
// GarlicTransfer Enhanced: only some saves of a game (enhanced/save_choice.js).
const liveSaves = window.GarlicSaveChoice?.live(document, {
  steer: request => window.saveTransfer.steer(request),
  entryOf: id => availableEntries.find(entry => entry.id === id),
});
if (liveSaves) byId('saveBrowser').querySelector('.save-search').before(liveSaves.card);
async function chooseSaves(entryId) {
  const entry = availableEntries.find(item => item.id === entryId);
  if (!entry || transferStartLocked() || activeTransfer) return;
  const rule = await window.GarlicSaveChoice.ask(document, entry);
  if (rule) await startDownload([entryId], Object.keys(rule).length ? { [entryId]: rule } : {});
}

// Function = Download Selection
async function startDownload(entryIds, choices = {}) {
  if (transferStartLocked() || activeTransfer) return false;
  if (!entryIds.length) {
    showStatus(uiText('Select at least one save to download.'));
    return false;
  }
  if (!browseSessionActive) {
    showStatus(uiText('The download session is not open. Browse the console again first.'));
    return false;
  }
  const version = browseSessionVersion;
  entryIds = [...new Set(entryIds)];
  // N2: the automatic backup replaces local copies without asking; they
  // were kept in "Auto backups" just before.
  if (!autoBackupHost && entryIds.some(id => downloadedEntryIds.has(id))) {
    downloadConfirmationPending = true;
    busy(false, { keepDialogs: true });
    let confirmed = false;
    try {
      confirmed = await confirmAction(uiText('Some selected games already have local copies. Download again and replace matching local files? New saves will be added; other local files will be kept.'));
    } finally {
      downloadConfirmationPending = false;
      busy(Boolean(activeTransfer), { keepDialogs: true });
    }
    if (!confirmed || transferStartLocked() || activeTransfer || !browseSessionActive || version !== browseSessionVersion) return false;
  }
  endFileProgress();
  requestedDownloadIds = entryIds;
  liveSaves?.begin();
  activeTransfer = 'download';
  logSection('download');
  fileProgressEnabled = true;
  busy(true);
  showStatus(uiText`Downloading ${entryIds.length} selected save(s) on the open Data Transfer session.`);
  try {
    await window.saveTransfer.select({ entryIds, choices });
    return true;
  } catch (error) {
    showStatus(uiText`Could not start download: ${error.message}`);
    activeTransfer = null;
    browseSessionActive = false;
    browseSessionVersion++;
    clearDownloadBrowser();
    busy(false);
    return false;
  }
}

// Function = Saves On The PS5
// GarlicTransfer Enhanced: the last save list read from each PS5 (browse,
// download or upload preparation) tells which saves it has. Data Transfer
// skips a save the PS5 already has without a word, so an upload is checked
// against that list before anything is sent.
const consoleSaveLists = new Map();
let runningUpload = null;
function consoleSaveKey(current = options()) {
  return String(current.hostId || current.clientHost || '').toUpperCase();
}
function rememberConsoleSaves(entries = [], current = options()) {
  const key = consoleSaveKey(current);
  if (!key) return false;
  const saves = entries.filter(entry => entry.kind === 'save');
  consoleSaveLists.set(key, {
    keys: new Set(saves.map(entry => `${String(entry.owner).toLowerCase()}|${String(entry.title).toUpperCase()}`)),
    libraryIds: new Set(saves.map(entry => entry.libraryEntryId).filter(id => id !== undefined).map(String)),
  });
}
function savesAlreadyOnConsole(current, userId, saves) {
  const list = consoleSaveLists.get(consoleSaveKey(current));
  if (!list) return [];
  const owner = String(userId || '').toLowerCase();
  return saves.filter(save => list.libraryIds.has(String(save.id))
    || list.keys.has(`${owner}|${String(save.title || '').toUpperCase()}`));
}
// After a finished upload the PS5 has these saves too.
function rememberUploadedSaves(current, userId, saves) {
  const key = consoleSaveKey(current);
  const list = consoleSaveLists.get(key) || { keys: new Set(), libraryIds: new Set() };
  for (const save of saves) {
    list.keys.add(`${String(userId).toLowerCase()}|${String(save.title || '').toUpperCase()}`);
    if (save.id !== undefined && save.id !== 'external') list.libraryIds.add(String(save.id));
  }
  consoleSaveLists.set(key, list);
}
async function confirmUploadOverExisting(saves) {
  const names = saves.map(save => save.name && save.name !== save.title ? `${save.name} (${save.title})` : save.title).join(', ');
  const message = uiText`The last save list read from this PS5 includes ${names}. Data Transfer never replaces a save the PS5 already has: it skips it and copies nothing. Delete it on the PS5 first with “Replace a save”. If you already deleted it, send anyway.`;
  if (window.GarlicDialog?.supported()) {
    return window.GarlicDialog.confirm(message, { title: uiText('Save already on the PS5'), confirmLabel: uiText('Send anyway') });
  }
  return confirmAction(message);
}

// Function = Saves For Another Account
// Library saves whose Account ID (the account they were re-signed for) is not
// the Account ID of the chosen PS5 user. Unknown IDs are not checked.
const ACCOUNT_ID = /^[0-9a-f]{16}$/i;

// Function = Outdated User List
// 0.5.0: the chosen PS5 user has no Account ID (user list saved by an older
// version), so the account check cannot run. Ask to refresh the list first.
async function confirmUploadWithOutdatedUser(saves, user, { allowSend = true }: any = {}) {
  if (ACCOUNT_ID.test(user.dataset.accountId || '') || !saves.some(save => ACCOUNT_ID.test(String(save.accountId || '')))) return true;
  const userName = user.dataset.name || user.value;
  const message = uiText`The user list saved for this PS5 is old: it has no Account ID for ${userName}, so the app cannot check that the save belongs to this user. The PS5 refuses a save signed for another account.`;
  if (!window.GarlicDialog?.supported()) return confirmAction(message);
  const choice = await window.GarlicDialog.choose(message, {
    title: uiText('Old user list'),
    detail: uiText('Refresh users reads the list again from the PS5 (it restarts the Data Transfer). Then prepare the upload again.'),
    choices: [
      { value: 'refresh', primary: true, label: uiText('Refresh users') },
      ...(allowSend ? [{ value: 'send', label: uiText('Send anyway') }] : []),
    ],
  });
  if (choice === 'refresh') { byId('refreshUploadUsersBtn')?.click(); return false; }
  return allowSend && choice === 'send';
}

function savesForAnotherAccount(saves, userAccountId) {
  const target = String(userAccountId || '').toLowerCase();
  if (!/^[0-9a-f]{16}$/.test(target)) return [];
  return saves.filter(save => /^[0-9a-f]{16}$/i.test(String(save.accountId || '')) && save.accountId.toLowerCase() !== target);
}
async function confirmUploadForAnotherAccount(saves, user, { allowSend = true }: any = {}) {
  const names = saves.map(save => save.name && save.name !== save.title ? `${save.name} (${save.title})` : save.title).join(', ');
  const accounts = [...new Set(saves.map(save => String(save.accountId || '').toLowerCase()))].join(', ');
  const userName = user.dataset.name || user.value;
  const message = allowSend
    ? uiText`${names} is re-signed for Account ID ${accounts}, not for ${userName} (Account ID ${user.dataset.accountId.toLowerCase()}). The PS5 refuses such a save ("Can't transfer data."). Re-sign it for this Account ID first, or send it anyway.`
    : uiText`${names} is in the folder of Account ID ${accounts}, not of ${userName} (Account ID ${user.dataset.accountId.toLowerCase()}). Re-sign it for this Account ID first: the PS5 refuses a save signed for another account.`;
  if (window.GarlicDialog?.supported()) {
    // N1 (0.5.0): copying to another PS5 or user goes through a re-sign,
    // opened in the Library with this user's Account ID already chosen.
    const choice = await window.GarlicDialog.choose(message, {
      title: uiText('Save for another account'),
      detail: uiText('Re-sign opens this save in the Library with the Account ID of this user already chosen. After Move to account folder, the app offers to send it right away.'),
      choices: [
        { value: 'resign', primary: true, label: uiText`Re-sign for ${userName}` },
        ...(allowSend ? [{ value: 'send', label: uiText('Send anyway') }] : []),
      ],
    });
    if (choice === 'resign') {
      hideUploadModal();
      const first = saves[0];
      const opened = await window.resignForAccount?.({ titleId: first.title, accountId: user.dataset.accountId, ownerId: first.accountId,
        userName });
      if (!opened) showStatus(uiText('This save is not in the Library. Download it first, then re-sign it.'));
      return false;
    }
    if (!allowSend) showStatus(uiText('Select saves belonging to the chosen account. Resign other saves before uploading them.'));
    return allowSend && choice === 'send';
  }
  if (!allowSend) { showStatus(message); return false; }
  return confirmAction(message);
}

// Function = Upload Entry
function uploadEntryId(option) {
  return availableUploadEntries.find(entry => String(entry.id) === option.value)?.id ?? Number(option.value);
}

async function startUploadSource() {
  if (transferStartLocked()) return;
  if (targetIdentityChanged) { showStatus(uiText('Choose the OFW console again before starting a transfer.')); return; }
  const selectedUser = controls.userSelect.selectedOptions[0];
  const externalSelected = [...controls.uploadSaveSelect.selectedOptions].some((option) => option.value === 'external');
  const selectedSaves = [...controls.uploadSaveSelect.selectedOptions].filter(option => option.value !== 'external');
  const entryIds = selectedSaves.map(uploadEntryId);
  const titleId = controls.externalTitleId.value.trim().toUpperCase();
  if (externalSelected && (entryIds.length || !externalUploadImage || !EXTERNAL_TITLE.test(titleId))) {
    showStatus(uiText('Select the external save by itself and enter its game ID: PPSA12345 for a PS5 game, CUSA12345 for a PS4 game.'));
    return;
  }
  if (!selectedUser || (!entryIds.length && !externalSelected)) {
    showStatus(uiText('Select one user and at least one downloaded entry before continuing.'));
    return;
  }
  const uploadKinds = new Set(entryIds.map((id) => {
    const entry = availableUploadEntries.find((candidate) => candidate.id === id);
    return entry?.kind === 'save' ? 'save' : 'other';
  }));
  if (!externalSelected && uploadKinds.size !== 1) {
    showStatus(uiText('Upload saves and other content in separate batches.'));
    return;
  }
  const storage = Boolean(pendingUploadOptions?.storage && !externalSelected);
  const uploadSaves = externalSelected ? [{ id: 'external', title: titleId }]
    : entryIds.map(id => availableUploadEntries.find(entry => entry.id === id)).filter(Boolean);
  // From the Library (Save storage) a save is sent with the account it is in:
  // a save of another account cannot go to this user. It used to stop here
  // with a status line, before the re-sign question (0.5.0): ask it instead,
  // without "Send anyway".
  if (storage) {
    const userAccount = String(selectedUser.dataset.accountId || '').toLowerCase();
    if (!ACCOUNT_ID.test(userAccount)) {
      await confirmUploadWithOutdatedUser(uploadSaves, selectedUser, { allowSend: false });
      return;
    }
    const mismatched = uploadSaves.filter(save => String(save.accountId || '').toLowerCase() !== userAccount);
    if (mismatched.length) {
      await confirmUploadForAnotherAccount(mismatched, selectedUser, { allowSend: false });
      return;
    }
  }
  const target = pendingUploadOptions || options();
  // A save re-signed for another account is refused by the PS5 ("Can't
  // transfer data."): ask before sending it to this user.
  if (!externalSelected && !await confirmUploadWithOutdatedUser(uploadSaves, selectedUser)) return;
  if (transferStartLocked() || activeTransfer) return;
  const otherAccount = externalSelected ? [] : savesForAnotherAccount(uploadSaves, selectedUser.dataset.accountId);
  if (otherAccount.length) {
    if (!await confirmUploadForAnotherAccount(otherAccount, selectedUser)) {
      showStatus(uiText('Re-sign the save for the Account ID of this PS5 user, then send it.'));
      return;
    }
    if (transferStartLocked() || activeTransfer) return;
  }
  const existing = savesAlreadyOnConsole(target, selectedUser.value, uploadSaves);
  if (existing.length) {
    if (!await confirmUploadOverExisting(existing)) {
      showStatus(uiText(UPLOAD_SKIPPED_HINT));
      return;
    }
    if (transferStartLocked() || activeTransfer) return;
  }
  const current = {
    ...target,
    userId: selectedUser.value,
    userName: selectedUser.dataset.name || 'user',
    entryIds,
    storage,
    uploadKind: externalSelected ? 'external' : uploadKinds.values().next().value,
    externalImage: externalSelected ? externalUploadImage : undefined,
    titleId: externalSelected ? titleId : undefined,
    // Transfer history (enhanced/transfer_watch.cjs): the title IDs sent.
    historyConsole: historyConsoleName(),
    historyTitles: uploadSaves.map(save => save.title || save.titleId).filter(Boolean).slice(0, 50),
  };
  // GarlicTransfer Enhanced 0.5.5 (A4): "Send one by one" makes a queue: one
  // transfer per save, the next one starts when the previous one ends, even
  // after an error. History groups them.
  const queued = byId('uploadOneByOne')?.checked === true && !externalSelected && entryIds.length > 1;
  uploadQueue = queued ? window.GarlicUploadQueue.create({ base: current, entryIds, saves: uploadSaves,
    userId: selectedUser.value }) : null;
  const first = queued ? window.GarlicUploadQueue.request(uploadQueue, 0) : current;
  await endBrowseSessionForUpload();
  if (transferStartLocked() || activeTransfer) return;
  activeTransfer = 'upload';
  showUploadModal();
  logSection('upload');
  runningUpload = { current: target, userId: selectedUser.value, saves: queued ? [uploadSaves[0]] : uploadSaves };
  busy(true);
  byId('uploadQueueLabel').hidden = true;
  controls.confirmUploadBtn.hidden = true;
  controls.userSelectLabel.hidden = true;
  controls.uploadSaveSelectLabel.hidden = true;
  byId('uploadUsersOutdated').hidden = true;
  showStatus(queued ? uiText`Upload queue: save 1 of ${entryIds.length}.`
    : uiText`Step 1/3: building metadata for ${externalSelected ? 1 : entryIds.length} entries.`);
  if (queued) appendLog(uiText`Upload queue: ${entryIds.length} saves, one transfer each.`);
  try {
    await window.saveTransfer.upload(first);
  } catch (error) {
    showStatus(uiText`Could not start upload: ${error.message}`);
    uploadQueue = null;
    activeTransfer = null;
    resetUploadUI();
    busy(false);
  }
}

// Function = Upload Queue
// 0.5.5 (A4): after each transfer of a queue, the next save, a few seconds
// later (the PS5 ends Data Transfer between two saves). Cancel stops the queue.
let uploadQueue = null;
let uploadQueueTimer = null;
function continueUploadQueue(outcome, message = '') {
  const queue = uploadQueue;
  if (!queue) return false;
  window.GarlicUploadQueue.record(queue, outcome, message);
  const next = window.GarlicUploadQueue.next(queue);
  if (next === null) {
    uploadQueue = null;
    const summary = window.GarlicUploadQueue.summary(queue);
    const line = uiText`Upload queue finished: ${summary.done} sent, ${summary.failed} failed.`;
    appendLog(line);
    showStatus(line);
    return false;
  }
  clearTimeout(uploadQueueTimer);
  uploadQueueTimer = setTimeout(() => { void sendQueuedUpload(queue, next); }, 4000);
  showStatus(uiText`Upload queue: save ${next + 1} of ${queue.items.length} in a few seconds. Keep the PS5 on.`);
  return true;
}
async function sendQueuedUpload(queue, index) {
  if (uploadQueue !== queue || accountClosing) return;
  if (activeTransfer || transferStartLocked()) {
    // Something else runs (a Browse, a download): try again shortly.
    uploadQueueTimer = setTimeout(() => { void sendQueuedUpload(queue, index); }, 3000);
    return;
  }
  const request = window.GarlicUploadQueue.request(queue, index);
  activeTransfer = 'upload';
  showUploadModal();
  logSection('upload');
  runningUpload = { current: queue.base, userId: queue.userId, saves: [queue.items[index].save].filter(Boolean) };
  busy(true);
  showStatus(uiText`Upload queue: save ${index + 1} of ${queue.items.length}.`);
  try {
    await window.saveTransfer.upload(request);
  } catch (error) {
    activeTransfer = null;
    runningUpload = null;
    busy(false);
    appendLog(`[error] ${error.message}`);
    continueUploadQueue('error', error.message);
  }
}
function stopUploadQueue() {
  clearTimeout(uploadQueueTimer);
  if (!uploadQueue) return;
  const summary = window.GarlicUploadQueue.summary(uploadQueue);
  uploadQueue = null;
  appendLog(uiText`Upload queue stopped: ${summary.done} sent, ${summary.failed} failed, ${summary.left} not sent.`);
}

function showUploadConfirmation({ entries = availableEntries, users = availableUsers }: any = {}) {
  rememberPrivateNames(users.map(user => user.name));
  // 0.5.0: a user list saved by an older version has no Account IDs.
  const outdatedUsers = users.some(user => !ACCOUNT_ID.test(String(user.accountId || '')));
  byId('uploadUsersOutdated').hidden = !outdatedUsers;
  availableUploadEntries = entries;
  externalUploadImage = null;
  externalUploadInfo = null;
  controls.externalTitleId.value = '';
  renderExternalTitleHint();
  controls.externalUploadControls.hidden = !users.length;
  controls.userSelect.replaceChildren();
  for (const user of users) {
    const option = document.createElement('option');
    option.value = user.id;
    option.dataset.name = user.name;
    option.dataset.accountId = user.accountId || '';
    option.textContent = `${user.name} (${user.id})`;
    controls.userSelect.appendChild(option);
  }
  if (pendingUploadAccountId) {
    const account = pendingUploadAccountId.toLowerCase();
    const matchingUser = users.find(user => String(user.accountId || '').toLowerCase() === account);
    if (!matchingUser && !outdatedUsers) {
      resetUploadUI();
      showStatus(uiText('The receiving PS5 has no matching PSN account. Resign the save before sending it to another account.'));
      return;
    }
    // An old user list cannot be matched: keep the upload open and let the
    // user refresh it (the notice above says how).
    if (matchingUser) controls.userSelect.value = matchingUser.id;
    pendingUploadAccountId = null;
    pendingUploadUserId = null;
  } else if (pendingUploadUserId) {
    const owner = pendingUploadUserId.toLowerCase();
    const matchingUser = users.find((user) => String(user.id).toLowerCase() === owner);
    if (matchingUser) controls.userSelect.value = matchingUser.id;
    pendingUploadUserId = null;
  } else if (pendingUploadUserName) {
    const matchingUser = users.find(user => user.name === pendingUploadUserName);
    if (matchingUser) controls.userSelect.value = matchingUser.id;
  }
  pendingUploadUserName = null;
  controls.uploadSaveSelect.replaceChildren();
  const downloadedEntries = entries.filter((entry) => entry.downloaded);
  // GarlicTransfer Enhanced: one group per PS5 user, in the user list order.
  // Saves from the Library are keyed by Account ID: they join the PS5 user
  // with that account, or a group of their own named after the account.
  const groups = new Map();
  const ownerUser = owner => {
    const key = String(owner ?? '').toLowerCase();
    return users.find(user => String(user.id).toLowerCase() === key || String(user.accountId || '').toLowerCase() === key);
  };
  const groupFor = owner => {
    const user = ownerUser(owner);
    const key = user ? `user:${String(user.id).toLowerCase()}` : `account:${String(owner ?? '').toLowerCase()}`;
    if (!groups.has(key)) {
      const group = document.createElement('optgroup');
      group.dataset.owner = user ? String(user.id) : String(owner ?? '');
      group.dataset.kind = user ? 'user' : 'account';
      groups.set(key, group);
    }
    return groups.get(key);
  };
  for (const user of users) groupFor(user.id);
  for (const entry of downloadedEntries) {
    const option = document.createElement('option');
    option.value = entry.id;
    option.dataset.privacyLabel = uiText`${entry.name || entry.title} (${entry.title})`;
    // GarlicTransfer Enhanced: the owner's PSN name, so two copies of the same
    // game tell their users apart (Privacy mode shows "User N" instead).
    option.dataset.privacyOwner = String(entry.owner ?? '');
    // The group heading already names the user or the account: no ID twice.
    option.textContent = uiText`${entry.name || entry.title} (${entry.title}) — entry ${entry.id}`;
    groupFor(entry.owner).appendChild(option);
  }
  for (const group of groups.values()) if (group.childElementCount) controls.uploadSaveSelect.appendChild(group);
  labelUploadGroups();
  void loadUploadAccountNames();
  if (pendingUploadEntryIds) {
    for (const option of controls.uploadSaveSelect.options) {
      option.selected = pendingUploadEntryIds.some(id => String(id) === option.value);
    }
    pendingUploadEntryIds = null;
  }
  if (pendingExternalUpload && users.length) {
    externalUploadImage = pendingExternalUpload.folder;
    void readExternalInfo(externalUploadImage);
    controls.externalTitleId.value = pendingExternalUpload.titleId;
    renderExternalTitleHint();
    const option = document.createElement('option'); option.value = 'external';
    option.textContent = pendingExternalUpload.titleId ? uiText`External save: ${pendingExternalUpload.titleId}`
      : uiText`External: ${String(pendingExternalUpload.folder).split(/[\\/]/).filter(Boolean).pop() || ''}`;
    option.dataset.privacyLabel = option.textContent;
    controls.uploadSaveSelect.appendChild(option);
    for (const item of controls.uploadSaveSelect.options) item.selected = item === option;
    pendingExternalUpload = null;
  }
  if (!users.length) {
    resetUploadUI();
    showStatus(uiText('No downloaded files are available. Download content before uploading it.'));
    return;
  }
  controls.userSelectLabel.hidden = false;
  controls.uploadSaveSelectLabel.hidden = false;
  controls.confirmUploadBtn.hidden = false;
  byId('uploadQueueLabel').hidden = false;
  renderCmpUpload();
  showStatus(uiText('Select downloaded entries, or add an external encrypted save.'));
}

// Function = Upload Group Labels
// The PS5 user's name, or "User N" in Privacy mode (same number as in the
// user list), so the group heading never shows a name while recording.
// Saved PSN account names (Settings → Saved accounts), for Library saves of
// an account that is not a user of this PS5.
let uploadAccountNames = new Map();
async function loadUploadAccountNames() {
  try {
    const state = await window.saveAccounts?.getState?.();
    uploadAccountNames = new Map((state?.accounts || []).map(account => [String(account.id).toLowerCase(), account.name || '']));
  } catch { uploadAccountNames = new Map(); }
  labelUploadGroups();
}
function labelUploadGroups() {
  const privateView = document.documentElement.classList.contains('youtube-mode');
  const userOptions = [...controls.userSelect.options];
  let accountNumber = 0;
  for (const group of controls.uploadSaveSelect.querySelectorAll('optgroup')) {
    const owner = group.dataset.owner.toLowerCase();
    const count = group.childElementCount;
    if (group.dataset.kind === 'account') {
      accountNumber++;
      const name = uploadAccountNames.get(owner);
      if (privateView) group.label = uiText`Account ${accountNumber} (${count})`;
      else group.label = name ? `${name} · ${group.dataset.owner} (${count})` : uiText`Account ID ${group.dataset.owner} (${count})`;
      continue;
    }
    const index = userOptions.findIndex(option => option.value.toLowerCase() === owner);
    if (privateView) group.label = uiText`User ${index + 1} (${count})`;
    else group.label = `${userOptions[index]?.dataset.name || group.dataset.owner} (${count})`;
  }
}
new MutationObserver(labelUploadGroups).observe(document.documentElement, { attributes: true, attributeFilter: ['class'] });

// Function = Upload Selection
// Function = Check Upload Saves Folder
// GarlicTransfer Enhanced: an upload needs the PS5 user list that a download
// keeps in the saves folder. Reading it on the PS5 again needs a console
// restart, so when it is missing the app says why and offers the folders that
// hold it (a wrong saves folder in Settings is the usual cause).
// Resolves 'fetch' (read the list on the PS5), 'retry' (folder changed) or
// null (cancelled).
async function checkUploadSavesFolder(current) {
  if (!window.GarlicDialog?.supported?.() || !window.garlicEnhanced?.savesFolderCheck) return 'fetch';
  const check = await window.garlicEnhanced.savesFolderCheck({ root: current.profileRoot, hostId: current.hostId })
    .catch(() => null);
  if (!check || check.manifest) return 'fetch';
  const candidate = check.candidates?.[0];
  const message = !check.exists ? uiText`The saves folder ${current.profileRoot} does not exist.`
    : check.saves ? uiText`The saves folder ${current.profileRoot} has no user list for this PS5 yet.`
      : uiText`The saves folder ${current.profileRoot} holds no save.`;
  const choices = [];
  if (candidate) {
    choices.push({ value: 'candidate', primary: true, label: candidate.manifest
      ? uiText`Use ${candidate.path} (knows this PS5, ${candidate.saves} save(s))`
      : uiText`Use ${candidate.path} (${candidate.saves} save(s))` });
  }
  choices.push({ value: 'choose', primary: !candidate, label: uiText('Choose the saves folder…') });
  choices.push({ value: 'fetch', label: uiText('Read the user list on the PS5 (restart needed)') });
  const answer = await window.GarlicDialog.choose(message, {
    title: uiText('PS5 user list missing'),
    detail: uiText('To send a save, the app needs the PS5 user list that a download keeps in the saves folder. Without it, the list is read on the PS5 again, which asks you to restart the console. If your saves are in another folder, choose it first.'),
    choices,
  });
  if (answer === 'fetch') return 'fetch';
  if (answer === 'candidate' && candidate) return await window.useSaveStorage?.(candidate.path) ? 'retry' : null;
  if (answer === 'choose') return await window.useSaveStorage?.() ? 'retry' : null;
  return null;
}

// GarlicTransfer Enhanced: the open Download session stays open while an
// upload is only being prepared, so going back to Download keeps the list.
// It ends when the PS5 is really needed: the upload itself, or reading the
// user list on the PS5 again.
async function endBrowseSessionForUpload() {
  if (!browseSessionActive) return;
  await window.saveTransfer.cancel();
  browseSessionActive = false;
  browseSessionVersion++;
  dataTransferArmedHost = null;
  clearDownloadBrowser();
}

// Users of the open Download session on the same PS5: the list the PS5 just
// gave, so a user that the saves folder does not know yet is offered too.
function mergeBrowseUsers(current, users = []) {
  if (!browseSessionActive || pendingBrowserHost !== current.clientHost) return users;
  const known = new Set(users.map(user => String(user.id).toLowerCase()));
  return [...users, ...availableUsers.filter(user => !known.has(String(user.id).toLowerCase()))];
}

let lastUploadRequest = null;
async function startUpload({ entryIds = null, userId = null, accountId = null, sourceAssets = null, external = null,
  storage = null, storageRoot = null, refreshUsers = false }: any = {}) {
  if (transferStartLocked()) return;
  lastUploadRequest = { entryIds, userId, accountId, sourceAssets, external, storage, storageRoot };
  pendingUploadEntryIds = entryIds;
  pendingUploadUserId = userId;
  pendingUploadAccountId = accountId;
  pendingExternalUpload = external;
  const current: any = options();
  if (sourceAssets) current.assets = sourceAssets;
  current.storage = storage === null ? Boolean(current.consoleManifest && !sourceAssets && !external) : storage === true;
  if (current.storage) {
    if (!/^[0-9a-f]{12}$/i.test(current.hostId)) {
      resetUploadUI();
      showStatus(uiText('Discover and select the receiving PS5 Console ID before uploading from Save storage.'));
      return;
    }
    current.consoleManifest = true;
    current.output = folderPaths.consoleProfilePath(current.profileRoot, current.hostId);
    current.metadata = folderPaths.consoleManifestPath(current.profileRoot, current.hostId);
    current.assets = folderPaths.joinProfilePath(current.profileRoot, 'Saves');
    current.libraryRoot = current.profileRoot;
    if (storageRoot) current.storageRoot = storageRoot;
  }
  if (!current.clientHost) {
    resetUploadUI();
    showStatus(uiText('Discover and select a console first.'));
    return;
  }
  byId('uploadDestination').hidden = false;
  if (transferStartLocked()) return;
  current.entryIds = [];
  pendingUploadOptions = current;
  const hasExplicitMetadata = Boolean(current.metadata) && !current.consoleManifest && !refreshUsers;
  const previousMetadata = transferMetadata(current);
  if (!refreshUsers) {
    try {
      await loadUploadInventory(current);
      return;
    } catch (error) {
      if (transferStartLocked()) return;
      if (hasExplicitMetadata) {
        resetUploadUI();
        showStatus(uiText`Could not read metadata inventory: ${error.message}`);
        return;
      }
      appendLog(`[metadata] no usable previous metadata at ${previousMetadata}; fetching from console`);
    }
  }
  if (!hasExplicitMetadata && !external && !refreshUsers) {
    const answer = await checkUploadSavesFolder(current);
    if (answer === 'retry') {
      resetUploadUI();
      return startUpload({ entryIds, userId, accountId, sourceAssets, external, storage, storageRoot });
    }
    if (answer !== 'fetch') {
      resetUploadUI();
      showStatus(uiText('Upload cancelled. Choose the saves folder in Settings, then prepare the upload again.'));
      return;
    }
    if (transferStartLocked()) return;
  }
  await endBrowseSessionForUpload();
  if (transferStartLocked() || pendingUploadOptions !== current) return;
  pendingBrowserHost = current.clientHost;
  pendingBrowserOutput = current.output;
  activeTransfer = 'upload-metadata';
  logSection('upload-metadata');
  busy(true);
  showStatus(uiText('Step 1/3: fetching the client user and save list before upload.'));
  try {
    await window.saveTransfer.download({ ...current, metadataOnly: true, entryIds: [] });
  } catch (error) {
    showStatus(uiText`Could not fetch metadata: ${error.message}`);
    activeTransfer = null;
    resetUploadUI();
    busy(false);
  }
}

function updateOracleMode() {
  updateCmpConnection();
  const remote = controls.useRemoteOracle.checked;
  controls.oracleHost.disabled = remote;
  const localHint = document.getElementById('localOracleHint');
  if (localHint) localHint.hidden = remote;
  controls.serverUrl.disabled = !remote;
  controls.workerKey.disabled = !remote;
}

// Function = Save Worker Mode
function saveWorkerMode(enabled, { report = true }: any = {}) {
  if (accountClosing) return Promise.resolve(false);
  controls.useRemoteOracle.checked = enabled;
  workerModeUnsaved = true;
  updateOracleMode();
  const request = ++workerModeVersion, settingsVersion = settingsSaveVersion;
  if (report) controls.settingsStatus.textContent = uiText('Saving worker mode…');
  const saving = workerModeQueue.then(() => {
    if (typeof window.saveTransfer.setWorkerMode !== 'function') throw new Error('Restart GarlicTransfer to update worker settings.');
    return window.saveTransfer.setWorkerMode(enabled);
  });
  workerModeQueue = saving.then(() => {
    if (request === workerModeVersion) workerModeUnsaved = false;
    if (report && request === workerModeVersion && settingsVersion === settingsSaveVersion && !accountClosing) {
      controls.settingsStatus.textContent = uiText('Worker mode saved.');
    }
    return true;
  }, error => {
    appendLog(`[settings] Could not save worker mode: ${error.message}`);
    if (request === workerModeVersion && !accountClosing) {
      const message = uiText`Could not save worker mode: ${error.message}`;
      if (report && settingsVersion === settingsSaveVersion) controls.settingsStatus.textContent = message;
      if (report && !activeTransfer && !browseSessionActive) showStatus(message);
    }
    return false;
  });
  return workerModeQueue;
}

// Function = Flush Worker Mode
async function flushWorkerMode({ retry = false }: any = {}) {
  let pending;
  do { pending = workerModeQueue; await pending; } while (pending !== workerModeQueue);
  if (retry && workerModeUnsaved) {
    await saveWorkerMode(controls.useRemoteOracle.checked, { report: false });
    do { pending = workerModeQueue; await pending; } while (pending !== workerModeQueue);
  }
  return !workerModeUnsaved;
}
controls.useRemoteOracle.addEventListener('change', () => { void saveWorkerMode(controls.useRemoteOracle.checked); });
updateOracleMode();

// The pages share one scroll area: each one keeps its own position.
const pageScroll = new Map();
function showPage(name) {
  if (name !== 'guided' && guidedMode?.ownsTransfer()) {
    showStatus(uiText('Finish or cancel the guided save session first.'));
    return;
  }
  const scroller = document.querySelector('.page-scroll');
  if (scroller && currentPage !== name) pageScroll.set(currentPage, scroller.scrollTop);
  const moved = currentPage !== name;
  currentPage = name;
  document.body.dataset.uiPage = name;
  updateConsoleDirection();
  cmpLayout.setPage(name);
  for (const el of document.querySelectorAll('.page')) el.hidden = true;
  const target = byId(`${name}Page`);
  if (target) target.hidden = false;
  for (const btn of document.querySelectorAll('.nav-item')) {
    btn.classList.toggle('active', btn.dataset.page === name);
  }
  if (scroller && moved) scroller.scrollTop = pageScroll.get(name) || 0;
  if (name === 'guided') guidedMode?.render();
}
for (const btn of document.querySelectorAll('.nav-item')) {
  btn.addEventListener('click', () => showPage(btn.dataset.page));
}

for (const page of ['console', 'download', 'upload', 'library', 'settings', 'crypto']) {
  window.GarlicUiActions.register(`open-${page}`, () => showPage(page));
}
window.GarlicUiActions.register('view-log', () => byId('logDock').classList.toggle('expanded'));
document.addEventListener('theme-layout-changed', event => {
  if (!event.detail?.active && currentPage === 'crypto') {
    void window.GarlicUiActions.run('open-library', { refresh: false });
  }
});
if (new URLSearchParams(location.search).get('page') === 'settings') showPage('settings');

byId('logToggle').addEventListener('click', () => {
  byId('logDock').classList.toggle('expanded');
});
byId('logCopyBtn').addEventListener('click', async () => {
  const button = byId('logCopyBtn');
  const fullLog = window.GarlicActivityLog ? window.GarlicActivityLog.rawText(controls.log) : controls.log.textContent;
  const content = window.YouTubeMode?.copyText(fullLog) ?? fullLog;
  let copied = false;
  try {
    await navigator.clipboard.writeText(content);
    copied = true;
  } catch {
    if (window.YouTubeMode?.enabled) {
      const safe = document.createElement('textarea');
      safe.value = window.YouTubeMode.copyText(content); safe.style.cssText = 'position:fixed;opacity:0;pointer-events:none';
      document.body.appendChild(safe);
      try { safe.focus(); safe.select(); copied = document.execCommand('copy'); }
      finally { safe.remove(); button.focus(); }
    } else {
      const range = document.createRange();
      range.selectNodeContents(controls.log);
      const selection = window.getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      copied = document.execCommand('copy');
      selection.removeAllRanges();
    }
  }
  button.textContent = copied ? uiText('Copied!') : uiText('Copy failed');
  setTimeout(() => { button.textContent = uiText('Copy'); }, 1500);
});

controls.discoverBtn.addEventListener('click', async () => {
  if (consoleSelectionLocked() || discoveryPending) return;
  const request = ++consoleScanVersion;
  discoveryPending = true;
  controls.discoverBtn.disabled = true;
  renderConsoleLocator();
  consoleLocatorStatus(uiText('Discovering consoles with SRCH…'));
  try {
    const consoles = labelConsoles(consoleInfo.normalizeConsoles(await window.saveTransfer.discover(options())));
    if (request !== consoleScanVersion || consoleSelectionLocked()) return;
    const notice = showLocatedConsoles(consoles);
    if (currentPage === 'guided' && consoles.some(console => console.type === 'PS5')) consoleLocatorStatus(uiText('Choose your PS5 to continue.'));
    else consoleLocatorStatus((consoles.length
      ? uiText`Found ${consoles.length} console(s). Choose JB for a helper or OFW for transfers.`
      : `${uiText('No consoles found. Check the network and firewall.')} ${uiText('Help → “The PS5 is not found?” checks this PC\'s network.')}`) + (notice ? ` ${notice}` : ''));
  } catch (error) {
    if (request === consoleScanVersion && !consoleSelectionLocked()) consoleLocatorStatus(uiText`Discovery failed: ${error.message}`);
  } finally {
    discoveryPending = false;
    controls.discoverBtn.disabled = accountClosing || Boolean(activeTransfer) || browseSessionActive;
    updateConsoleLocatorBusy();
    guidedMode?.render();
  }
});

controls.manualConnectBtn.addEventListener('click', async () => {
  if (consoleSelectionLocked() || manualConnectionPending) return;
  const host = consoleInfo.canonicalIPv4(controls.manualHost.value.trim());
  if (!host) {
    consoleLocatorStatus(uiText('Enter a valid PS5 IPv4 address.'));
    return;
  }
  const request = ++consoleScanVersion;
  manualConnectionPending = true;
  controls.manualConnectBtn.disabled = true;
  renderConsoleLocator();
  consoleLocatorStatus(uiText`Contacting PS5 at ${host}…`);
  try {
    const consoles = labelConsoles(consoleInfo.normalizeConsoles(await window.saveTransfer.discover({ ...options(), targetHost: host })));
    if (request !== consoleScanVersion || consoleSelectionLocked()) return;
    const selected = consoles.find(console => console.host === host && console.type === 'PS5');
    if (!selected) {
      consoleLocatorStatus(`${uiText`No PS5 responded at ${host}. Check the address and network.`} ${uiText('Help → “The PS5 is not found?” checks this PC\'s network.')}`);
      return;
    }
    showLocatedConsoles(consoles);
    selectTransferConsole(selected);
    consoleLocatorStatus(uiText`Using ${selected.name || 'PS5'} at ${host} (${formatFirmware(selected.firmware)}).`);
  } catch (error) {
    if (request === consoleScanVersion && !consoleSelectionLocked()) consoleLocatorStatus(uiText`Could not use ${host}: ${error.message}`);
  } finally {
    manualConnectionPending = false;
    controls.manualConnectBtn.disabled = accountClosing || Boolean(activeTransfer) || browseSessionActive;
    updateConsoleLocatorBusy();
  }
});

let deviceAuthorizationPending = false;
const authorizationDescriptionDefault = uiText('Remote oracle and online save tools require an authorized GarlicTransfer installation. Authorize this app with your GarlicSaves account to continue.');
function hideDeviceAuthFallback() {
  controls.deviceAuthFallback.hidden = true;
}
function showAuthorizationRequired() {
  if (!deviceAuthorizationPending) {
    controls.authorizationDescription.textContent = authorizationDescriptionDefault;
    controls.authorizationFallback.hidden = true;
    controls.authorizationNowBtn.disabled = false;
    controls.authorizationNowBtn.textContent = uiText('Authorize now');
  }
  if (!controls.authorizationModal.open) controls.authorizationModal.showModal();
}
controls.authorizationCancelBtn.addEventListener('click', () => controls.authorizationModal.close());
controls.authorizationNowBtn.addEventListener('click', () => {
  controls.authorizationDescription.textContent = uiText('Authorize in your browser. Keep this window open while you approve the request.');
  controls.authorizationNowBtn.disabled = true;
  controls.authorizationNowBtn.textContent = uiText('Waiting for approval…');
  if (currentPage !== 'guided') showPage('settings');
  controls.authorizeDeviceBtn.click();
});
async function copyAuthorizationLink(input, button) {
  let copied = false;
  try {
    if (!navigator.clipboard?.writeText) throw new Error('Clipboard API unavailable');
    await navigator.clipboard.writeText(input.value);
    copied = true;
  } catch {
    input.focus();
    input.select();
    copied = document.execCommand('copy');
  }
  button.textContent = copied ? uiText('Copied!') : uiText('Select link');
  if (!copied) { input.focus(); input.select(); }
  setTimeout(() => { button.textContent = uiText('Copy link'); }, 1500);
}
controls.deviceAuthCopyBtn.addEventListener('click', () => copyAuthorizationLink(controls.deviceAuthUrl, controls.deviceAuthCopyBtn));
controls.authorizationCopyBtn.addEventListener('click', () => copyAuthorizationLink(controls.authorizationUrl, controls.authorizationCopyBtn));
window.saveTransfer.onDeviceEvent?.(detail => {
  if (detail?.type === 'required') {
    showAuthorizationRequired();
    return;
  }
  if (detail?.type === 'pending' || detail?.type === 'browser-open-failed') {
    const browserFailed = detail.type === 'browser-open-failed';
    const expiresInMinutes = Math.ceil((detail.expiresIn || 600) / 60);
    const manualAuthorization = uiText`Could not open the default browser. Copy the link below into your browser to authorize. The code expires in ${expiresInMinutes} minutes.`;
    controls.deviceAuthUrl.value = detail.verificationUri;
    controls.deviceAuthCode.textContent = detail.userCode;
    controls.deviceAuthFallback.hidden = false;
    controls.deviceAuthStatus.textContent = browserFailed ? manualAuthorization
      : uiText`Approve the request in your browser. The code expires in ${expiresInMinutes} minutes.`;
    controls.authorizationUrl.value = detail.verificationUri;
    controls.authorizationCode.textContent = detail.userCode;
    controls.authorizationFallback.hidden = false;
    controls.authorizationDescription.textContent = browserFailed ? manualAuthorization
      : uiText`Authorize in your browser. If your browser doesn't open, copy the link below. The code expires in ${expiresInMinutes} minutes.`;
  }
});
controls.authorizeDeviceBtn.addEventListener('click', async () => {
  if (accountClosing || deviceAuthorizationPending) return;
  deviceAuthorizationPending = true;
  controls.authorizeDeviceBtn.disabled = true;
  controls.settingsSave.disabled = true;
  hideDeviceAuthFallback();
  controls.authorizationFallback.hidden = true;
  controls.deviceAuthStatus.textContent = uiText('Starting installation authorization…');
  try {
    const result = await window.saveTransfer.authorizeDevice({ serverUrl: controls.serverUrl.value.trim(), proxyUrl: controls.proxyUrl.value.trim() });
    await loadSettings();
    controls.deviceAuthStatus.textContent = uiText`Authorized${result.authorizedUser ? uiText` as ${result.authorizedUser}` : ''}. This installation has its own credential.`;
    controls.authorizationModal.close();
    document.dispatchEvent(new CustomEvent('garlic-authorized'));
    guidedMode?.render();
  } catch (error) {
    const message = uiText(String(error.message || error).replace(/^Error invoking remote method ['"]device:authorize['"]: (?:Error: )?/, ''));
    controls.deviceAuthStatus.textContent = uiText`Authorization failed: ${message}`;
    if (controls.authorizationModal.open) controls.authorizationDescription.textContent = uiText`Authorization failed: ${message}`;
  } finally {
    deviceAuthorizationPending = false;
    controls.authorizeDeviceBtn.disabled = false;
    guidedMode?.render();
    controls.settingsSave.disabled = accountClosing;
    hideDeviceAuthFallback();
    if (controls.authorizationModal.open) {
      controls.authorizationNowBtn.disabled = false;
      controls.authorizationNowBtn.textContent = uiText('Try again');
    }
  }
});

function canReloadLanguage() {
  return !accountClosing && !activeTransfer && !browseSessionActive && !finishConfirmationPending
    && !deviceAuthorizationPending && !proxyTestPending && !discoveryPending && !manualConnectionPending && !firewallPending && !networkChanging && !pairingPreferencePending && !pairingActionPending && !decryptedWorkspace
    && !document.querySelector('dialog[open]');
}

controls.rememberPairing.addEventListener('change', async () => {
  if (accountClosing || pairingPreferencePending) return;
  const enabled = controls.rememberPairing.checked;
  pairingPreferencePending = true;
  controls.rememberPairing.disabled = true;
  controls.rememberPairingStatus.hidden = false;
  controls.rememberPairingStatus.dataset.state = 'saving';
  controls.rememberPairingStatus.textContent = uiText('Saving settings…');
  try {
    const settings = await window.saveTransfer.getSettings();
    await window.saveTransfer.saveSettings({ ...settings, rememberPairing: enabled });
    controls.rememberPairingStatus.dataset.state = 'saved';
    controls.rememberPairingStatus.textContent = uiText('Saved');
  } catch (error) {
    controls.rememberPairing.checked = !enabled;
    controls.rememberPairingStatus.dataset.state = 'error';
    controls.rememberPairingStatus.textContent = uiText`Could not save pairing preference: ${error.message}`;
  } finally {
    pairingPreferencePending = false;
    controls.rememberPairing.disabled = accountClosing;
  }
});

for (const input of [controls.proxyUrl, controls.serverUrl]) {
  input.addEventListener('input', () => {
    proxyTestVersion++;
    controls.proxyTestStatus.dataset.state = '';
    controls.proxyTestStatus.textContent = uiText('Address changed. Test again to check this configuration.');
  });
}
controls.proxyTestBtn.addEventListener('click', async () => {
  if (accountClosing || proxyTestPending) return;
  if (!controls.proxyUrl.value.trim()) {
    controls.proxyTestStatus.dataset.state = 'error';
    controls.proxyTestStatus.textContent = uiText('Enter a proxy address before testing.');
    return;
  }
  const request = ++proxyTestVersion;
  proxyTestPending = true;
  controls.proxyTestBtn.disabled = true;
  controls.proxyTestStatus.dataset.state = 'testing';
  controls.proxyTestStatus.textContent = uiText('Testing proxy connection…');
  try {
    const result = await window.saveTransfer.testProxy({ proxyUrl: controls.proxyUrl.value.trim(), serverUrl: controls.serverUrl.value.trim() });
    if (result.error) throw new Error(result.error);
    if (request !== proxyTestVersion || accountClosing) return;
    controls.proxyTestStatus.dataset.state = 'success';
    controls.proxyTestStatus.textContent = uiText`Proxy is working. Connected to ${result.target} in ${result.elapsedMs} ms (HTTP ${result.status}). Save settings to keep this address.`;
  } catch (error) {
    if (request !== proxyTestVersion || accountClosing) return;
    controls.proxyTestStatus.dataset.state = 'error';
    controls.proxyTestStatus.textContent = uiText`Proxy test failed: ${uiText(error.message)}`;
  } finally {
    proxyTestPending = false;
    controls.proxyTestBtn.disabled = accountClosing;
  }
});

controls.settingsSave.addEventListener('click', async () => {
  if (accountClosing) return;
  const request = ++settingsSaveVersion;
  const editVersion = firmwareLimitEditVersion;
  const entered = controls.jbFirmwareLimit?.value ?? consoleInfo.DEFAULT_JB_FIRMWARE;
  const current = options();
  const limit = consoleInfo.normalizeFirmwareLimit(entered);
  if (!limit) {
    controls.settingsStatus.textContent = uiText`Enter the maximum JB firmware as major.two digits, for example ${consoleInfo.DEFAULT_JB_FIRMWARE}.`;
    return;
  }
  current.jbFirmwareLimit = limit;
  let languageChanged = false;
  try {
    controls.settingsStatus.textContent = uiText('Saving settings…');
    if (workerModeUnsaved && !await flushWorkerMode({ retry: true })) throw new Error('Worker mode was not saved. Check the log and retry.');
    languageChanged = await window.saveTransfer.saveSettings({
      ...current, interface: controls.interface.value.trim(), output: profileRoot || current.output, uiLanguage: controls.uiLanguage.value,
    });
    if (request !== settingsSaveVersion || accountClosing) return;
    const latest = controls.jbFirmwareLimit?.value ?? consoleInfo.DEFAULT_JB_FIRMWARE;
    if (controls.jbFirmwareLimit && editVersion === firmwareLimitEditVersion && latest === entered) {
      controls.jbFirmwareLimit.value = limit;
    }
    if (!languageChanged) {
      controls.settingsStatus.textContent = consoleInfo.normalizeFirmwareLimit(latest) === limit
        ? uiText('Settings saved to config.ini.')
        : uiText('Settings saved. Newer firmware-limit edits are not saved yet.');
      return;
    }
    const deferred = uiText('Language saved. Finish the current work and save settings again to apply it.');
    if (canReloadLanguage()) {
      await savedAccounts?.prepareClose();
      if (canReloadLanguage() && await window.saveTransfer.reloadLanguage()) return;
    }
    controls.settingsStatus.textContent = deferred;
  } catch (error) {
    if (request === settingsSaveVersion && !accountClosing) {
      controls.settingsStatus.textContent = languageChanged
        ? uiText`Language saved, but could not reload: ${error.message}`
        : uiText`Could not save settings: ${uiText(error.message)}`;
    }
  }
});

controls.consoleNetwork.hidden = !(window.saveTransfer.networkStatusAvailable ?? window.saveTransfer.firewallAvailable);
controls.firewallHelperBtn.hidden = !window.saveTransfer.firewallAvailable;
controls.firewallHelperBtn.addEventListener('click', async () => {
  if (accountClosing || firewallPending || networkChanging) return;
  firewallPending = true;
  updateNetworkButtons();
  controls.firewallHelperBtn.disabled = true;
  controls.firewallStatus.textContent = uiText('Requesting Windows permission for local network access…');
  try {
    await window.saveTransfer.runFirewallHelper();
    controls.firewallStatus.textContent = uiText('Local network access is allowed until GarlicTransfer closes.');
  } catch (error) {
    controls.firewallStatus.textContent = uiText`Could not allow local network access: ${error.message}`;
  } finally {
    firewallPending = false;
    controls.firewallHelperBtn.disabled = accountClosing || networkChanging;
    updateNetworkButtons();
  }
});

// Function = Update Notice
const requiredUpdate = window.UpdatePrompt.create(document, {
  canPresent: () => document.readyState !== 'loading' && canReloadLanguage(),
  beforePresent: () => savedAccounts?.waitForChanges(),
  onDownload: url => window.saveTransfer.openUpdate(url),
  // GarlicTransfer Enhanced: install in place (auto_update.cjs).
  onInstall: typeof window.saveTransfer.installUpdate === 'function' ? () => window.saveTransfer.installUpdate() : undefined,
  openLink: url => window.garlicEnhanced?.openLink(url),
  text: uiText,
});
let updateDownloadUrl = '', updateAutoInstall = false;
// Function = Update Progress
window.saveTransfer.onUpdateProgress?.(detail => {
  requiredUpdate.progress?.(detail);
  if (detail.phase === 'install') controls.updateStatus.textContent = uiText('Installing the update. GarlicTransfer Enhanced restarts by itself.');
  else if (detail.phase === 'download') {
    const percent = detail.total > 0 ? ` ${Math.min(100, Math.floor(detail.received / detail.total * 100))}%` : '';
    controls.updateStatus.textContent = `${uiText('Downloading the update…')}${percent}`;
  }
});
// Function = Update Button
function showUpdateButton(result) {
  updateDownloadUrl = result.downloadUrl;
  updateAutoInstall = result.autoInstall === true && typeof window.saveTransfer.installUpdate === 'function';
  controls.updateOpenBtn.textContent = updateAutoInstall ? uiText('Install update') : uiText('Open download');
  controls.updateOpenBtn.hidden = !result.updateAvailable;
}
let updateCheckVersion = 0;
// Function = Check Updates
controls.updateCheckBtn.addEventListener('click', async () => {
  const request = ++updateCheckVersion;
  controls.updateCheckBtn.disabled = true;
  controls.updateOpenBtn.hidden = true;
  controls.updateStatus.textContent = uiText('Checking for updates…');
  try {
    const result = await window.saveTransfer.checkForUpdates();
    if (request !== updateCheckVersion) return;
    showUpdateButton(result);
    controls.updateStatus.textContent = result.updateAvailable
      ? uiText`Version ${result.latestVersion} is available.`
      : uiText('You are up to date.');
    requiredUpdate.offer(result, { force: true });
  } catch (error) {
    if (request === updateCheckVersion) controls.updateStatus.textContent = uiText`Could not check for updates: ${error.message}`;
  } finally {
    if (request === updateCheckVersion) controls.updateCheckBtn.disabled = false;
  }
});
controls.updateOpenBtn.addEventListener('click', async () => {
  if (!updateDownloadUrl) return;
  controls.updateOpenBtn.disabled = true;
  if (updateAutoInstall) {
    try {
      controls.updateStatus.textContent = uiText('Downloading the update…');
      await window.saveTransfer.installUpdate();
    } catch (error) {
      controls.updateStatus.textContent = uiText`Could not install the update: ${error.message}`;
      controls.updateOpenBtn.disabled = false;
    }
    return;
  }
  try {
    await window.saveTransfer.openUpdate(updateDownloadUrl);
  } catch (error) {
    controls.updateStatus.textContent = uiText`Could not open the download link: ${error.message}`;
  } finally {
    controls.updateOpenBtn.disabled = false;
  }
});

// Function = Startup Update
async function checkForUpdatesOnStartup() {
  if (updateCheckVersion !== 0) return;
  const request = ++updateCheckVersion;
  try {
    const result = await window.saveTransfer.checkForUpdates();
    if (request !== updateCheckVersion || !result.updateAvailable) return;
    showUpdateButton(result);
    controls.updateStatus.textContent = uiText`Update Available! Version ${result.latestVersion}`;
    showStatus(uiText`Update Available! Version ${result.latestVersion}`);
    requiredUpdate.offer(result);
  } catch {}
}


async function loadSettings() {
  const settings = await window.saveTransfer.getSettings();
  for (const [name, value] of Object.entries(settings)) {
    const control = controls[name];
    if (!control || name === 'uiLayout') continue;
    if (name === 'useRemoteOracle' && workerModeVersion) continue;
    if (control.type === 'checkbox') control.checked = Boolean(value);
    else control.value = String(value ?? '');
  }
  profileRoot = controls.output.value || 'dt_downloads';
  byId('saveStorageRoot').value = profileRoot;
  applyConsoleProfile();
  await skinAppearance.reload(settings.uiLayout);
  updateOracleMode();
  if (settings.installationId) {
    controls.deviceAuthStatus.textContent = uiText`Authorized${settings.authorizedUser ? uiText` as ${settings.authorizedUser}` : ''}. This installation has its own credential.`;
  }
  renderConsoleLocator(); updateConsoleDirection();
  window.saveTransfer.version().then((version) => {
    controls.appVersion.textContent = `v${version}`;
  });
}
controls.consoleSelect.addEventListener('change', applyConsoleProfile);

// Function = First Paint
function firstPaint() {
  if (typeof window.requestAnimationFrame !== 'function') return Promise.resolve();
  const frames = new Promise(resolve => window.requestAnimationFrame(() => window.requestAnimationFrame(resolve)));
  // GarlicTransfer Enhanced: the window stays hidden until the skin is ready,
  // and a hidden window gets about one frame per second, so this wait alone
  // added a second to every start. The main process still waits for
  // Chromium's "ready-to-show" paint before it shows the window.
  void document.body?.offsetHeight;
  return Promise.race([frames, new Promise(resolve => setTimeout(resolve, 30))]);
}

// Function = Start Interface
async function startInterface() {
  try {
    await loadSettings();
    await skinAppearance.whenReady();
    await firstPaint();
  } catch (error) {
    showStatus(uiText`Could not load settings: ${error.message}`);
  }
  try { await window.saveTransfer.appearanceReady?.(); }
  catch (error) { appendLog(`[startup] ${error.message}`); }
  void checkForUpdatesOnStartup();
}
void startInterface();

// Function = Pairing Console
function currentPairingConsole(console) {
  if (!console) return null;
  return locatedConsoles.find(item => item.host === console.host
    && item.hostId === console.hostId && consoleFirmware(item) === consoleFirmware(console));
}

// Function = Pairing Action
function pairingActionAllowed(console) {
  return !consoleSelectionLocked() && !discoveryPending && !manualConnectionPending && !firewallPending
    && window.saveTransfer.pairingAvailable && console?.type === 'PS5'
    && consoleInfo.hasPairingIdentity(console.hostId, console.firmware);
}

// Function = Pair Console
async function pairLocatedConsole(console) {
  const current = currentPairingConsole(console);
  if (!pairingActionAllowed(current) || !['unpaired', 'previous'].includes(current.pairing)) return;
  selectTransferConsole(current);
  const request = ++pairingActionVersion;
  const selected = options();
  activeTransfer = 'pair';
  showPairingModal();
  busy(true);
  showStatus(uiText('Starting the pairing listener. Follow the instructions in the pairing window.'));
  try {
    await window.saveTransfer.pair(selected);
  } catch (error) {
    if (request !== pairingActionVersion || activeTransfer !== 'pair') return;
    activeTransfer = null;
    hidePairingModal();
    busy(false);
    showStatus(uiText`Could not start pairing: ${error.message}`);
  }
}

// Function = Forget Console
async function forgetLocatedConsole(console) {
  const current = currentPairingConsole(console);
  if (!pairingActionAllowed(current) || !['paired', 'previous'].includes(current.pairing)
      || typeof window.saveTransfer.forgetPairing !== 'function') return;
  const hostId = current.hostId;
  const identity = { hostId, systemVersion: consoleFirmware(current) };
  pairingActionPending = true;
  locatorPairingVersion++;
  busy(Boolean(activeTransfer), { keepDialogs: true });
  try {
    const result = await window.saveTransfer.forgetPairing(identity);
    if (result?.status !== 'unpaired') throw new Error('The saved pairing could not be forgotten.');
    if (accountClosing) return;
    locatorPairingVersion++;
    for (const item of locatedConsoles) {
      if (item.hostId !== hostId) continue;
      item.pairing = 'unpaired';
      consoleLocator?.updatePairing(item.host, 'unpaired');
    }
    showStatus(uiText('Saved pairing forgotten. Pair this PS5 again to enable save transfers.'));
  } catch (error) {
    pairingRefreshPending = true;
    if (!accountClosing) showStatus(uiText`Could not forget pairing: ${error.message}`);
  } finally {
    pairingActionPending = false;
    busy(Boolean(activeTransfer), { keepDialogs: true });
    if (pairingRefreshPending && !accountClosing) void refreshLocatorPairing();
  }
}

// Function = Cancel Pairing
async function cancelPairing(event?) {
  if (activeTransfer !== 'pair') return;
  event?.preventDefault();
  if (controls.pairingCancelBtn.disabled) return;
  const request = pairingActionVersion;
  controls.pairingCancelBtn.disabled = true;
  try {
    await window.saveTransfer.cancel();
  } catch (error) {
    if (request === pairingActionVersion && activeTransfer === 'pair') {
      controls.pairingCancelBtn.disabled = false;
      showStatus(uiText`Could not cancel pairing: ${error.message}`);
    }
    return;
  }
  if (request !== pairingActionVersion || activeTransfer !== 'pair') return;
  pairingActionVersion++;
  activeTransfer = null;
  hidePairingModal();
  busy(false);
  showStatus(uiText('Pairing cancelled.'));
}
controls.pairingModal.addEventListener('cancel', cancelPairing);
controls.pairingCancelBtn.addEventListener('click', cancelPairing);

controls.uploadModalCloseBtn.addEventListener('click', hideUploadModal);

controls.downloadBtn.addEventListener('click', () => browseSaves(false));
// GarlicTransfer Enhanced: Back Up All Saves = browse, then download every
// save the PS5 lists as soon as the list is ready.
let backupAllPending = false;
// N2 (0.5.0): the PS5 of a daily automatic backup, until its download ends.
let autoBackupHost = '';
async function backUpAll() {
  if (transferStartLocked() || activeTransfer) return;
  backupAllPending = true;
  showStatus(uiText('Back up all saves: listing the saves on the PS5 first.'));
  await browseSaves(false);
  if (!activeTransfer && !browseSessionActive) {
    backupAllPending = false;
    autoBackupHost = '';
  }
}
document.getElementById('backupAllBtn')?.addEventListener('click', () => {
  autoBackupHost = '';
  void backUpAll();
});
async function continueBackupAll() {
  if (!backupAllPending) return;
  backupAllPending = false;
  const ids = availableEntries.filter(entry => entry.kind === 'save').map(entry => entry.id);
  if (!ids.length) {
    showStatus(uiText('The PS5 has no saves to back up.'));
    autoBackupHost = '';
    return;
  }
  if (autoBackupHost) {
    // Keep the Library copies this download replaces (the last 3 days).
    try {
      const kept = await window.garlicEnhanced?.autoBackupSnapshot?.({ root: profileRoot, hostId: autoBackupHost,
        users: availableUsers.map(user => user.id) });
      if (kept) appendLog(uiText`Automatic backup: the previous copies are kept in ${kept.folder}.`);
    } catch (error) {
      appendLog(uiText`Automatic backup stopped: the previous copies could not be kept (${error.message}).`);
      autoBackupHost = '';
      return;
    }
  }
  appendLog(uiText`Back up all saves: downloading ${ids.length} save(s).`);
  setTimeout(() => { void startDownload(ids); }, 0);
}

// Function = Maybe Auto Backup
// N2: runs "Back Up All Saves" once a day when the selected, paired PS5
// answers and nothing else is going on.
function maybeAutoBackup() {
  const auto = window.GarlicAutoBackup;
  const selected = selectedConsoleInfo();
  const located = locatedConsoles.find(console => console.host === selected.host);
  if (!auto || !selected.hostId || located?.pairing !== 'paired' || selectedConsoleMissing) return;
  if (transferStartLocked() || activeTransfer || browseSessionActive || accountClosing || document.querySelector('dialog[open]')) return;
  if (!auto.due(selected.hostId)) return;
  auto.started(selected.hostId);
  autoBackupHost = selected.hostId;
  appendLog(uiText`Automatic backup: the PS5 (${selected.host}) is here, backing up all its saves (once a day, Settings → When the app starts).`);
  void backUpAll();
}
// GarlicTransfer Enhanced: History → "Download these saves again" lists the
// saves, then ticks the ones with the same names; "Send these saves again"
// prepares the upload with the same Library saves and PS5 user.
let redoDownloadNames = null;
window.redoTransfer = async (entry) => {
  if (!entry || accountClosing) return;
  if (transferStartLocked() || activeTransfer) {
    showStatus(uiText('Finish the current transfer first.'));
    return;
  }
  const wanted = String(entry.consoleName || '');
  if (wanted && historyConsoleName() !== wanted) {
    const option = [...controls.consoleSelect.options].find(item => item.dataset.consoleName === wanted);
    if (!option) {
      showPage('console');
      showStatus(uiText`Find ${wanted} on the Console page first, then try again from History.`);
      return;
    }
    controls.consoleSelect.value = option.value;
    controls.consoleSelect.dispatchEvent(new Event('change'));
  }
  if (entry.kind === 'upload') {
    const ids = Array.isArray(entry.redo?.entryIds) ? entry.redo.entryIds.map(Number) : [];
    if (!ids.length) return;
    showPage('upload');
    pendingUploadUserName = entry.userName || null;
    await startUpload({ entryIds: ids, storage: entry.redo.storage === true });
    return;
  }
  redoDownloadNames = new Set((entry.names || []).map(name => String(name).trim().toLowerCase()).filter(Boolean));
  if (!redoDownloadNames.size) { redoDownloadNames = null; return; }
  showPage('download');
  if (browseSessionActive) { continueRedoDownload(); return; }
  showStatus(uiText('Listing the saves on the PS5 to find the ones from History.'));
  await browseSaves(false);
  if (!activeTransfer && !browseSessionActive) redoDownloadNames = null;
};
function continueRedoDownload() {
  if (!redoDownloadNames) return;
  const names = redoDownloadNames;
  redoDownloadNames = null;
  const matches = availableEntries.filter(entry => entry.kind === 'save'
    && names.has(String(entry.name || entry.title || '').trim().toLowerCase()));
  selectedEntryIds.clear();
  for (const entry of matches) selectedEntryIds.add(entry.id);
  renderEntries();
  showStatus(matches.length
    ? uiText`${matches.length} save(s) from History are ticked. Click Download selected.`
    : uiText('None of the saves from History are on this PS5 now.'));
}
controls.downloadSelectedBtn.addEventListener('click', () => startDownload([...selectedEntryIds]));

// Function = Compare With Library
// 0.5.5 (A5): what is only on the PS5, only on this PC, or on both. "Download
// what is missing" ticks the saves only on the PS5 and downloads them.
let compareMissing = [];
async function openLibraryComparison() {
  if (!window.GarlicSaveCompare || activeTransfer) return;
  let library = [];
  try { library = (await window.saveTransfer.storageInventory())?.entries || []; } catch { library = []; }
  const users = new Map(availableUsers.map(user => [String(user.id).toLowerCase(), user.name]));
  const result = window.GarlicSaveCompare.compare(availableEntries, library);
  compareMissing = result.ps5Only.map(entry => entry.id);
  const label = entry => {
    const name = entry.name && entry.name !== 'Unknown title' && entry.name !== entry.title ? `${entry.name} · ${entry.title}` : entry.title;
    const user = users.get(String(entry.owner || '').toLowerCase());
    return user ? `${name} — ${user}` : name;
  };
  const fill = (id, items, text, mark: (item: any) => string = () => '') => {
    const list = byId(id);
    list.replaceChildren(...items.map(item => {
      const row = document.createElement('li');
      row.textContent = text(item);
      const note = mark(item);
      if (note) { row.dataset.state = 'differs'; row.title = note; row.append(' ', Object.assign(document.createElement('span'), { className: 'compare-differs', textContent: note })); }
      row.dataset.youtubePrivate = '';
      return row;
    }));
    if (!items.length) list.append(Object.assign(document.createElement('li'), { className: 'compare-empty', textContent: uiText('None') }));
  };
  fill('compareListPs5', result.ps5Only, label);
  fill('compareListBoth', result.both, pair => label(pair.ps5), pair => (pair.sameSize ? '' : uiText('different size')));
  fill('compareListPc', result.pcOnly, label);
  byId('compareCountPs5').textContent = String(result.ps5Only.length);
  byId('compareCountBoth').textContent = String(result.both.length);
  byId('compareCountPc').textContent = String(result.pcOnly.length);
  const differs = result.both.filter(pair => !pair.sameSize).length;
  byId('compareSummary').textContent = uiText`${result.ps5Only.length} only on the PS5, ${result.both.length} on both (${differs} with another size), ${result.pcOnly.length} only on this PC.`;
  byId('compareDownloadBtn').disabled = !compareMissing.length || Boolean(activeTransfer) || transferStartLocked();
  const modal = byId('compareModal');
  if (!modal.open) modal.showModal();
}
byId('compareLibraryBtn')?.addEventListener('click', () => { void openLibraryComparison(); });
byId('compareCloseBtn')?.addEventListener('click', () => byId('compareModal').close());
byId('compareDownloadBtn')?.addEventListener('click', () => {
  byId('compareModal').close();
  const ids = compareMissing.filter(id => availableEntries.some(entry => entry.id === id));
  if (!ids.length || activeTransfer || transferStartLocked()) return;
  selectedEntryIds.clear();
  for (const id of ids) selectedEntryIds.add(id);
  renderEntries();
  void startDownload(ids);
});
async function openDownloadLocation(entryId) {
  if (transferStartLocked() || activeTransfer || openingDownloadFolder) return;
  openingDownloadFolder = true;
  updateSelection();
  try {
    const entry = availableEntries.find(item => item.id === entryId);
    await window.saveTransfer.openDownloadFolder({ output: browserOutput || options().output,
      entryId: entry?.libraryEntryId ?? entryId });
  } catch (error) {
    showStatus(uiText`Could not open save location: ${error.message}`);
  } finally {
    openingDownloadFolder = false;
    updateSelection();
  }
}
controls.selectAllEntries.addEventListener('change', () => {
  if (accountClosing) return;
  selectedEntryIds.clear();
  if (controls.selectAllEntries.checked) {
    for (const entry of (cmpLayout.active ? cmpLayout.visibleRemoteEntries() : availableEntries)) selectedEntryIds.add(entry.id);
  }
  renderEntries();
});
controls.uploadBtn.addEventListener('click', () => startUpload());
// GarlicTransfer Enhanced: read the user list on the PS5 again (a user added
// to the PS5, or one the saves folder does not know yet).
byId('refreshUploadUsersBtn')?.addEventListener('click', () => {
  if (transferStartLocked() || activeTransfer) return;
  const request = lastUploadRequest || {};
  const selected = [...controls.uploadSaveSelect.selectedOptions].filter(option => option.value !== 'external').map(uploadEntryId);
  startUpload({ ...request, entryIds: selected.length ? selected : request.entryIds,
    userId: controls.userSelect.value || request.userId, accountId: null, refreshUsers: true });
});
controls.confirmUploadBtn.addEventListener('click', startUploadSource);
// Function = Finish Download Session
async function finishDownloadSession() {
  if (transferStartLocked() || !browseSessionActive || activeTransfer || finishConfirmationPending) return;
  finishConfirmationPending = true;
  const version = browseSessionVersion;
  updateDownloadSessionControls();
  try {
    if (!await confirmAction(uiText('Close Data Transfer and reboot the console now?'))) return;
    if (accountClosing || !browseSessionActive || activeTransfer || version !== browseSessionVersion) return;
    activeTransfer = 'finish';
    busy(true);
    showStatus(uiText('Sending DisconnectPS5. The console will reboot.'));
    await window.saveTransfer.finish();
  } catch (error) {
    if (version !== browseSessionVersion || (activeTransfer && activeTransfer !== 'finish')) return;
    activeTransfer = null;
    showStatus(uiText`Could not finish the download session: ${error.message}`);
    busy(false);
  } finally {
    finishConfirmationPending = false;
    updateDownloadSessionControls();
  }
}
controls.finishBtn.addEventListener('click', finishDownloadSession);
controls.localFinishDownloadBtn.addEventListener('click', finishDownloadSession);
controls.cancelBtn.addEventListener('click', async () => {
  if (activeTransfer === 'pair') return cancelPairing();
  if (activeTransfer === 'save-editor') {
    await cancelMySaveOperation();
    return;
  }
  endFileProgress('Cancelled');
  downloadedAccountOffers.clear();
  stopUploadQueue();
  await window.saveTransfer.cancel();
  activeTransfer = null;
  hidePairingModal();
  resetUploadUI();
  browseSessionActive = false;
  browseSessionVersion++;
  clearDownloadBrowser();
  busy(false);
  showStatus(uiText('Transfer cancelled.'));
  refreshConsolePresenceSoon();
});
controls.powerBtn.addEventListener('click', async () => {
  if (accountClosing) return;
  await window.saveTransfer.power();
  controls.powerBtn.hidden = true;
  showStatus(uiText('Power signal sent. Continue the transfer on the client console.'));
});

function transferStatus(event) {
  if (event.type === 'status' && event.progress) {
    const { entryId, current, total } = event.progress;
    return uiText`Downloading entry ${entryId} (${current}/${total}).`;
  }
  if (event.destination && Array.isArray(event.entryIds)) {
    return uiText`Downloaded ${event.entryIds.length} selected entries to ${event.destination}`;
  }
  return window.GarlicBackendText ? window.GarlicBackendText.text(event.message) : uiText(event.message);
}

// Function = Transfer Steps
// Writes each transfer step as a plain sentence in the activity log, so the
// simple view tells what happened and what to do next (GarlicTransfer Enhanced).
const UPLOAD_SENT = 'Save data sent. Waiting for the console to disconnect.';
// Upload errors that come before any save data reached the PS5.
const UPLOAD_NOTHING_SENT = new Set([
  'The console closed the connection before any save data was sent. Please retry Data Transfer.',
  'The PS5 stopped answering before any save data was sent.',
]);
const UPLOAD_SKIPPED_HINT = 'If this save is already on the PS5, the PS5 skips it. Delete it on the PS5 first, with “Replace a save” on the Upload page, then send it again.';
const DOWNLOAD_CLOSED = 'Disconnect sent. The console is rebooting.';
// GarlicTransfer Enhanced: one heading per transfer in the log.
const LOG_SECTIONS = {
  'browse': () => uiText('Download: listing the saves on the PS5'),
  'download': () => uiText('Download: sending the selected saves to this PC'),
  'upload-metadata': () => uiText('Upload: reading the PS5 users'),
  'upload': () => uiText('Upload: sending saves to the PS5'),
  'local': () => uiText('Local transfer'),
};
const LOG_SECTION_RAW = {
  'browse': 'Download: listing the saves on the PS5',
  'download': 'Download: sending the selected saves to this PC',
  'upload-metadata': 'Upload: reading the PS5 users',
  'upload': 'Upload: sending saves to the PS5',
  'local': 'Local transfer',
};
// Function = PS5 Errors
// enhanced/ps5_errors.js: when the PS5 stops a transfer, the log and a window
// show the error code and what to do (English, like the PS5's codes).
const ps5Errors = window.GarlicPs5Errors?.tracker() || null;
function showPs5Error(error) {
  if (!error) return;
  window.GarlicActivityLog?.appendStep?.(controls.log, { raw: window.GarlicPs5Errors.text(error).split('\n')[0], text: `PS5 error ${error.code}: ${error.title}`, level: 'error' });
  void window.GarlicPs5Errors.show(error);
}
// enhanced/connection_watch.js: what to do when this PC loses its network.
const connectionWatch = window.GarlicConnectionWatch?.create() || null;
function logSection(kind) {
  ps5Errors?.start(kind);
  if (LOG_SECTIONS[kind]) window.GarlicActivityLog?.section?.(controls.log, { raw: LOG_SECTION_RAW[kind], text: LOG_SECTIONS[kind]() });
}
function logTransferStep(event) {
  const log = window.GarlicActivityLog;
  if (!log?.appendStep) return;
  const message = typeof event.message === 'string' ? event.message : '';
  const step = (raw, text, level = 'step') => log.appendStep(controls.log, { raw, text, level });
  switch (event.type) {
    case 'pairingStarted':
      log.setContext({ closing: '' });
      step('Pairing started.', uiText('Pairing started. On the PS5, open Data Transfer and choose GarlicTransfer Pairing.'));
      break;
    case 'paired':
      step(message, transferStatus(event), 'success');
      break;
    case 'status':
      if (!message) break;
      if (message === UPLOAD_SENT) log.setContext({ closing: 'upload' });
      step(message, transferStatus(event), message === 'Transfer stopped.' || event.level === 'warning' ? 'warning'
        : message === UPLOAD_SENT ? 'success' : 'step');
      break;
    case 'entries': {
      const saves = (event.entries || []).filter(entry => entry.kind === 'save').length;
      step(`Save list received: ${saves} save(s).`, uiText`Save list received: ${saves} save(s) on the PS5.`, 'success');
      break;
    }
    case 'ready':
      step(message, uiText('Ready: choose the saves to download, then click Download.'), 'success');
      break;
    case 'downloaded':
      step(message, transferStatus(event), 'success');
      break;
    case 'done':
      if (event.metadataOnly) {
        if (event.consoleDisconnected) log.setContext({ closing: 'download' });
        step(message, transferStatus(event), 'success');
        if (activeTransfer !== 'upload-metadata') {
          step('You can now select the saves to download.', uiText('You can now select the saves to download.'), 'success');
        }
        break;
      }
      if (message === DOWNLOAD_CLOSED) log.setContext({ closing: 'download' });
      step(message, transferStatus(event), 'success');
      break;
    case 'connection':
      if (event.state === 'lost') step('The connection of this PC was lost. Waiting for it to come back.', uiText('Connection lost: put the Wi-Fi or the cable back within 3 minutes, the transfer goes on by itself.'), 'warning');
      else step('The connection of this PC is back.', uiText('Connected again: the transfer goes on.'), 'success');
      break;
    case 'error':
      log.setContext({ closing: '' });
      break;
    default:
  }
}

window.saveTransfer.onEvent((event) => {
  logTransferStep(event);
  connectionWatch?.event(event);
  if (event.type === 'done' || event.type === 'error' || (event.type === 'status' && event.message === 'Transfer stopped.')) {
    refreshConsolePresenceSoon({ report: event.type === 'error' });
  }
  if (event.type === 'log') {
    appendLog(event.message);
    ps5Errors?.line(event.message);
  }
  if (event.type === 'file-progress') { updateFileProgress(event); liveSaves?.progress(event); }
  if (event.type === 'download-file') liveSaves?.file(event);
  if (['downloaded', 'error', 'canceled', 'ready', 'done'].includes(event.type)) liveSaves?.end();
  if (event.type === 'pairingStarted') {
    activeTransfer = 'pair';
    showPairingModal();
    busy(true);
  }
  if (event.type === 'paired') {
    pairingActionVersion++;
    hidePairingModal();
    activeTransfer = null;
    busy(false);
    void refreshLocatorPairing();
    showStatus(transferStatus(event));
  }
  if (event.type === 'powerRequired') showPowerModal();
  if (event.type === 'status') {
    showStatus(transferStatus(event));
    if (event.step === 3) hidePowerModal();
    if (event.message === 'Transfer stopped.') {
      // 0.5.5 (A4): the PS5 ended this save early; Cancel already stopped the queue.
      if (uploadQueue && activeTransfer === 'upload') setTimeout(() => continueUploadQueue('stopped', event.message), 0);
      endFileProgress('Stopped');
      downloadedAccountOffers.clear();
      activeTransfer = null;
      resetUploadUI();
      browseSessionActive = false;
      browseSessionVersion++;
      clearDownloadBrowser();
      busy(false);
    }
  }
  if (event.type === 'entries') {
    byId('saveBrowser').hidden = false;
    if (browserHost !== null && browserHost !== pendingBrowserHost) {
      selectedEntryIds.clear();
      downloadedEntryIds.clear();
    }
    browserHost = pendingBrowserHost;
    browserOutput = pendingBrowserOutput || options().output;
    availableEntries = event.entries || [];
    availableUsers = event.users || [];
    rememberPrivateNames(availableUsers.map(user => user.name));
    rememberConsoleSaves(availableEntries, activeTransfer === 'upload-metadata' && pendingUploadOptions ? pendingUploadOptions : options());
    if (options().consoleManifest) downloadedEntryIds.clear();
    for (const entry of availableEntries) {
      if (entry.downloaded) downloadedEntryIds.add(entry.id);
    }
    renderEntries();
  }
  if (event.type === 'ready') {
    endFileProgress();
    browseSessionActive = true;
    browseSessionVersion++;
    dataTransferArmedHost = browserHost;
    activeTransfer = null;
    availableUsers = event.users || availableUsers;
    controls.metadata.value = transferMetadata();
    showStatus(transferStatus(event));
    busy(false);
    continueBackupAll();
    continueRedoDownload();
  }
  if (event.type === 'error' || (event.type === 'done' && !event.metadataOnly && !browseSessionActive)) {
    backupAllPending = false;
    redoDownloadNames = null;
  }
  if (autoBackupHost && event.type === 'downloaded') {
    window.GarlicAutoBackup?.succeeded(autoBackupHost);
    appendLog(uiText('Automatic backup done. The next one comes in a day at the soonest.'));
    autoBackupHost = '';
  } else if (autoBackupHost && event.type === 'error') {
    autoBackupHost = '';
  }
  if (event.type === 'downloaded') {
    endFileProgress();
    if ((activeTransfer === 'download' || browseSessionActive) && !guidedMode?.ownsTransfer()) captureDownloadedAccounts(event);
    for (const id of event.entryIds || requestedDownloadIds) downloadedEntryIds.add(id);
    controls.metadata.value = transferMetadata();
    renderEntries();
    showStatus(transferStatus(event));
    controls.powerBtn.hidden = true;
    refreshDownloadedStorage();
  }
  if (event.type === 'done' && event.metadataOnly) {
    downloadedAccountOffers.clear();
    const mode = activeTransfer;
    const entries = availableEntries, users = event.users || [];
    browseSessionActive = false;
    browseSessionVersion++;
    dataTransferArmedHost = event.consoleDisconnected ? null : browserHost;
    activeTransfer = null;
    availableUsers = event.users || [];
    controls.metadata.value = transferMetadata();
    clearDownloadBrowser();
    if (mode === 'upload-metadata') {
      pendingUploadOptions.metadata = controls.metadata.value;
      if (pendingUploadOptions.consoleManifest) {
        const pending = pendingUploadOptions;
        busy(false);
        void loadUploadInventory(pending).catch(error => {
          if (pendingUploadOptions !== pending || accountClosing) return;
          resetUploadUI();
          showStatus(uiText`Could not read console manifest: ${error.message}`);
        });
        return;
      }
      showUploadConfirmation({ entries, users });
    } else {
      showStatus(uiText('Save list ready. Select saves to download, or select downloaded saves to upload.'));
    }
    busy(false);
    return;
  }
  if (event.type === 'done') {
    const mode = activeTransfer;
    if (mode === 'download' && !guidedMode?.ownsTransfer()) captureDownloadedAccounts(event);
    const host = browserHost;
    browseSessionActive = false;
    browseSessionVersion++;
    if (mode === 'finish') dataTransferArmedHost = null;
    activeTransfer = null;
    if (mode === 'upload') {
      if (runningUpload) rememberUploadedSaves(runningUpload.current, runningUpload.userId, runningUpload.saves);
      resetUploadUI();
      if (continueUploadQueue('done')) { runningUpload = null; busy(false); return; }
    }
    runningUpload = null;
    if (mode === 'download') {
      dataTransferArmedHost = event.consoleDisconnected ? null : host;
      controls.metadata.value = transferMetadata();
      refreshDownloadedStorage();
    }
    if (mode === 'download' || mode === 'finish') offerDownloadedAccounts();
    else downloadedAccountOffers.clear();
    clearDownloadBrowser();
    showStatus(transferStatus(event));
    busy(false);
    controls.powerBtn.hidden = true;
  }
  if (event.type === 'error') {
    const failedUpload = activeTransfer === 'upload';
    // 0.5.5 (A4): a failed save of a queue does not stop the next ones.
    if (failedUpload && uploadQueue) setTimeout(() => continueUploadQueue('error', event.message), 0);
    runningUpload = null;
    endFileProgress('Failed');
    downloadedAccountOffers.clear();
    activeTransfer = null;
    resetUploadUI();
    hidePairingModal();
    browseSessionActive = false;
    browseSessionVersion++;
    dataTransferArmedHost = null;
    clearDownloadBrowser();
    // Plain wording for known errors (activity_log.js, GarlicTransfer Enhanced).
    const reason = window.GarlicActivityLog?.describe(`[error] ${event.message}`).text || event.message;
    showStatus(uiText`Stopped: ${reason}\nCheck the log and the current step, then retry.`);
    appendLog(`[error] ${event.message}`);
    const ps5Error = ps5Errors?.error(event.message);
    showPs5Error(ps5Error);
    // GarlicTransfer Enhanced 0.5.0: a code, a title and what to do for the
    // other known errors (enhanced/error_catalog.js).
    const known = ps5Error ? null : window.GarlicErrorCatalog?.classify(event.message);
    if (known) window.GarlicActivityLog?.appendStep?.(controls.log, { raw: `[${known.code}] ${event.message}`, text: window.GarlicErrorCatalog.line(known, uiText), level: 'error' });
    // GarlicTransfer Enhanced 0.5.2: one visible line per error. The code
    // line (or the PS5 error line) says it all, so the plain lines of the
    // same error just above it go under "Show technical details".
    if (known || ps5Error) window.GarlicActivityLog?.quietDuplicates?.(controls.log, reason);
    // GarlicTransfer Enhanced: the usual reason the PS5 sends nothing back.
    if (failedUpload && UPLOAD_NOTHING_SENT.has(event.message)) {
      window.GarlicActivityLog?.appendStep(controls.log, { raw: UPLOAD_SKIPPED_HINT, text: uiText(UPLOAD_SKIPPED_HINT), level: 'warning' });
    }
    busy(false);
    controls.powerBtn.hidden = true;
  }
});

async function addExternalUpload(folder = false) {
  if (accountClosing) return;
  const image = folder ? await window.saveTransfer.chooseExternalFolder() : await window.saveTransfer.chooseExternalSave(options().output);
  if (accountClosing || !image) return;
  useExternalImage(image);
}
// Function = External Info
// Reads the names and sizes of the external save files, then shows them.
function externalSizeText(bytes) {
  const value = Number(bytes) || 0;
  return value >= 0x40000000 ? `${(value / 0x40000000).toFixed(2)} GiB` : `${(value / 0x100000).toFixed(1)} MiB`;
}
async function readExternalInfo(image) {
  externalUploadInfo = null;
  let info = null;
  try { info = await window.saveTransfer.externalInfo?.(image); } catch {}
  if (externalUploadImage !== image) return;
  externalUploadInfo = info && Array.isArray(info.files) ? info : null;
  const option = [...controls.uploadSaveSelect.options].find((item) => item.value === 'external');
  if (option && externalUploadInfo) {
    const count = externalUploadInfo.files.length;
    option.title = `${count === 1 ? uiText`${count} file` : uiText`${count} files`} · ${externalSizeText(externalUploadInfo.bytes)}`;
  }
  renderCmpUpload();
}
function useExternalImage(image) {
  pendingExternalUpload = null;
  externalUploadImage = image;
  void readExternalInfo(image);
  let option = [...controls.uploadSaveSelect.options].find((item) => item.value === 'external');
  if (!option) {
    option = document.createElement('option');
    option.value = 'external';
    controls.uploadSaveSelect.appendChild(option);
  }
  for (const item of controls.uploadSaveSelect.options) item.selected = false;
  option.textContent = uiText`External: ${image.split(/[\\/]/).pop()}`;
  option.dataset.privacyLabel = option.textContent;
  option.selected = true;
  const title = image.toUpperCase().match(/(?:PPSA|CUSA)[0-9]{5}/);
  controls.externalTitleId.value = title ? title[0] : '';
  renderCmpUpload();
  renderExternalTitleHint();
  showStatus(uiText('External save added. Check the game ID (PPSA or CUSA) and destination user, then click Upload.'));
}
controls.addExternalSaveBtn.addEventListener('click', () => addExternalUpload(false));
controls.addExternalFolderBtn.addEventListener('click', () => addExternalUpload(true));

async function addExternalZip() {
  let result;
  try {
    result = await window.saveTransfer.chooseExternalZip(options().output);
  } catch (error) {
    // Say why the ZIP was refused instead of doing nothing.
    const reason = String(error?.message || error).replace(/^Error invoking remote method '[^']+': (?:Error: )?/, '');
    showStatus(uiText`Could not use this ZIP: ${reason}`);
    return;
  }
  if (!result) return;
  useExternalZip(result);
}
function useExternalZip(result) {
  pendingExternalUpload = null;
  externalUploadImage = result.folder;
  void readExternalInfo(result.folder);
  let option = [...controls.uploadSaveSelect.options].find((item) => item.value === 'external');
  if (!option) {
    option = document.createElement('option');
    option.value = 'external';
    controls.uploadSaveSelect.appendChild(option);
  }
  for (const item of controls.uploadSaveSelect.options) item.selected = false;
  option.textContent = uiText`External: ${result.folder.split(/[\\/]/).pop()}`;
  option.dataset.privacyLabel = option.textContent;
  option.selected = true;
  controls.externalTitleId.value = result.titleId || '';
  renderCmpUpload();
  showStatus(result.titleId
    ? uiText`ZIP extracted and added (title ${result.titleId}). Check the destination user, then click Upload.`
    : uiText('ZIP extracted and added. Enter the game ID (PPSA or CUSA) and destination user, then click Upload.'));
  renderExternalTitleHint();
}
controls.addExternalZipBtn.addEventListener('click', () => addExternalZip());

// GarlicTransfer Enhanced: drop a save file, save folder or save ZIP anywhere
// on the Upload page once the upload is prepared.
{
  const page = document.getElementById('uploadPage');
  const fileDrag = event => Array.from(event.dataTransfer?.types || []).includes('Files');
  const uploadReady = () => !controls.externalUploadControls.hidden && !activeTransfer && !accountClosing;
  let depth = 0;
  const clear = () => { depth = 0; page?.classList.remove('upload-drop-active'); };
  // A drop works before Prepare Upload too: the upload is prepared with the
  // dropped save. Each handler stops here, because the Library's handler on
  // the document refuses file drops everywhere else (dropEffect "none", the
  // crossed-out cursor).
  const canDrop = () => uploadReady() || (!activeTransfer && !accountClosing && !transferStartLocked());
  page?.addEventListener('dragenter', event => {
    if (!fileDrag(event)) return;
    event.preventDefault(); event.stopPropagation();
    depth++;
    page.dataset.dropHint = uiText('Drop the save file, save folder or save ZIP to add it');
    page.dataset.dropBlockedHint = uiText('Finish the current transfer first, then drop the save here.');
    page.classList.add('upload-drop-active');
    page.classList.toggle('upload-drop-blocked', !canDrop());
  });
  page?.addEventListener('dragover', event => {
    if (!fileDrag(event)) return;
    event.preventDefault(); event.stopPropagation();
    event.dataTransfer.dropEffect = canDrop() ? 'copy' : 'none';
  });
  page?.addEventListener('dragleave', event => {
    if (!fileDrag(event)) return;
    event.stopPropagation();
    if (--depth <= 0) clear();
  });
  page?.addEventListener('drop', async event => {
    clear();
    if (!fileDrag(event)) return;
    event.preventDefault(); event.stopPropagation();
    if (!canDrop()) {
      showStatus(uiText('Finish the current transfer first, then drop the save here.'));
      return;
    }
    const files = Array.from<File>(event.dataTransfer.files || []);
    if (files.length !== 1) { showStatus(uiText('Drop one save file, save folder or save ZIP at a time.')); return; }
    if (typeof files[0].path !== 'string' || !files[0].path.trim()) {
      showStatus(uiText('This item has no local file path. Drop it from your file manager.'));
      return;
    }
    try {
      if (/\.zip$/i.test(files[0].name)) showStatus(uiText('Extracting the dropped ZIP…'));
      const item = await window.saveTransfer.useDroppedUploadItem(files[0].path, options().output);
      if (accountClosing || !item) return;
      if (!uploadReady()) {
        // Not prepared yet: prepare the upload with this save, like
        // "Upload from Library" does.
        const folder = item.kind === 'zip' ? item.folder : item.path;
        const titleId = String(item.titleId || folder.toUpperCase().match(/(?:PPSA|CUSA)[0-9]{5}/)?.[0] || '');
        showStatus(uiText('Preparing the upload with the dropped save…'));
        await startUpload({ external: { folder, titleId } });
        return;
      }
      if (item.kind === 'zip') useExternalZip(item);
      else useExternalImage(item.path);
    } catch (error) {
      showStatus(uiText`Could not add the dropped item: ${error.message}`);
    }
  });
  window.addEventListener('blur', clear);
  document.addEventListener('dragend', clear);
}

async function exportSelectedZip() {
  const selected = [...controls.uploadSaveSelect.selectedOptions].filter((option) => option.value !== 'external');
  if (selected.length !== 1) {
    showStatus(uiText('Select exactly one downloaded save above, then click Export as ZIP.'));
    return;
  }
  const entryId = uploadEntryId(selected[0]);
  const entry = availableUploadEntries.find(item => item.id === entryId);
  const suggestedName = `${controls.externalTitleId.value.trim() || entry?.title || `save-entry-${entryId}`}.zip`;
  try {
    const result = await window.saveTransfer.exportEntryZip(pendingUploadOptions?.assets || options().assets, entryId, suggestedName,
      Boolean(pendingUploadOptions?.storage));
    if (!result) { showStatus(uiText('Export canceled.')); return; }
    showStatus(uiText`Saved ${result.file_count} file(s) (${result.title_id}) to ${result.archive}`);
  } catch (error) {
    showStatus(uiText`Could not export ZIP: ${error.message}`);
  }
}
controls.exportZipBtn.addEventListener('click', () => exportSelectedZip());

// Guided Save uses the transfer session of the app, and its own folder for the backup.
if (window.GarlicGuidedMode && window.saveTransfer.guidedBegin) {
  guidedMode = window.GarlicGuidedMode.create({
    document, api: window.saveTransfer,
    actions: {
      authorized: () => Boolean(controls.workerKey.value.trim() && controls.installationId.value),
      worker: () => ({ useRemoteOracle: controls.useRemoteOracle.checked, oracleHost: controls.oracleHost.value.trim() }),
      openWorkerSettings: () => {
        showPage('settings');
        controls.useRemoteOracle.scrollIntoView({ block: 'center' });
        controls.useRemoteOracle.focus({ preventScroll: true });
      },
      busy: () => Boolean(activeTransfer || transferStartLocked() || discoveryPending || deviceAuthorizationPending),
      sessionOpen: () => browseSessionActive,
      consoles: () => locatedConsoles,
      target: () => locatedConsoles.find(console => console.host === options().clientHost),
      select: console => { selectTransferConsole(console); guidedMode.render(); },
      discover: () => controls.discoverBtn.click(),
      signIn: () => showAuthorizationRequired(),
      pair: console => pairLocatedConsole(console),
      browse: session => browseSaves(false, {
        ...options(), consoleManifest: true, profileRoot: session.root, libraryRoot: session.root,
        output: session.output, metadata: session.metadata, assets: session.assets,
      }),
      download: ids => startDownload(ids),
      chooseImport: () => window.saveEditor.chooseInput(),
      finish: async () => {
        if (!browseSessionActive || activeTransfer) throw new Error('The PS5 download session is not ready.');
        activeTransfer = 'finish';
        logSection('finish');
        busy(true);
        await window.saveTransfer.finish();
      },
      upload: async id => {
        if (activeTransfer || transferStartLocked()) throw new Error('Another transfer is running.');
        activeTransfer = 'upload';
        logSection('upload');
        showUploadModal();
        busy(true);
        try {
          await window.saveTransfer.guidedUpload(id, options());
        } catch (error) {
          activeTransfer = null;
          busy(false);
          throw error;
        }
      },
      confirm: confirmAction,
      cancel: async () => {
        await window.saveTransfer.cancel();
        activeTransfer = null;
        browseSessionActive = false;
        browseSessionVersion++;
        clearDownloadBrowser();
        busy(false);
      },
      cancelPrepare: () => window.saveEditor.cancel(),
      openBackup: folder => window.saveEditor.show(folder),
    },
  });
  window.saveTransfer.onEvent(event => guidedMode.handle(event));
  window.saveTransfer.onGuidedEvent(event => guidedMode.status(event));
  document.addEventListener('transfer-state-changed', () => guidedMode.render());
}
