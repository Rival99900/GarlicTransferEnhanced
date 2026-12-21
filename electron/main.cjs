// GarlicTransfer Enhanced 0.5.0: before any other module, so every folder
// creation gets the Windows fix (Node 22 "mkdir '\\?'" errors).
require('./enhanced/mkdir_fix.cjs').install();
const { loadSkins, getSkinMascot, getSkinTheme, resolveSkinAsset, externalSkinsFolder } = require('./skins.cjs');
const { registerSkinScheme, registerSkinHandler } = require('./skin_protocol.cjs');
const { PROJECT, supportLink, aboutInfo, publicSupportLinks } = require('./enhanced/project.cjs');
const { resolveMetadata, readManifestEntry, localSaveFile, consoleManifest, consoleSaveFolder } = require('./download_layout.cjs');
const { metadataPath, otherDataPath, consoleProfilePath } = require('./folder_paths.js');
const externalFiles = require('./enhanced/external_files.cjs');
const chromeOs = require('./enhanced/chromeos.cjs');
const { app, BrowserWindow, ipcMain, dialog, shell, protocol, Notification, session, screen } = require('electron');
const { spawn } = require('node:child_process');
const childProcess = require('node:child_process');
const fs = require('node:fs');
const net = require('node:net');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { getNetworkStatus, openAdapterProperties, setNetworkProfile, runPowerShell, elevate } = require('./windows_network.cjs');
const { allowFirewallAccess } = require('./windows_firewall.cjs');
const { startRemoteOracle, stopRemoteOracle } = require('./remote_oracle.cjs');
const { loadSettings, saveSettings } = require('./config.cjs');
const { authorizeDevice } = require('./device_auth.cjs');
const { checkForUpdates, isUpdateUrl } = require('./updates.cjs');
const autoUpdate = require('./enhanced/auto_update.cjs');
const { normalizeProxyUrl, testProxy, fetchRemote } = require('./proxy.cjs');
const i18n = require('./i18n.js');
const { titleName } = require('./titles.cjs');
const { pairingPrefixPath, existingPairingPrefix, pairingInfo, pairingInfos, forgetPairings } = require('./pairing_store.cjs');
const { registerSaveEditor, stopSaveJobs, hasActiveSaveJob } = require('./save_editor.cjs');
const { LocalPcStore } = require('./local_pc.cjs');
const { LocalFolderStore } = require('./local_folder.cjs');
const { inspectInputs, inspectArchives } = require('./save_platform.cjs');
const { AccountStore } = require('./account_store.cjs');
const { registerAccountClose } = require('./account_close.cjs');
const { createStartup } = require('./window_startup.cjs');
const { LocalHelper } = require('./local_helper.cjs');
const { recordConsoleNames } = require('./console_names.cjs');
const { resourceRoot, localWorkerElf, workDir, pythonBin, defaultDownloads, legacyDownloads } = require('./paths.cjs');
const { importUpstreamData } = require('./enhanced/upstream_import.cjs');
const { setAsideRefusedPairing, keepSessionPairings, forgetSavedPairings } = require('./enhanced/pairing_recovery.cjs');
const { migrationStatus, copyLibrary, rememberDecision } = require('./enhanced/library_migration.cjs');
const { createUploadWatch, uploadStopMs } = require('./enhanced/upload_watch.cjs');
const { readState: readWindowState, trackWindow } = require('./enhanced/window_state.cjs');
const { openSessionLog, readTail } = require('./enhanced/session_log.cjs');
const { checkLinuxPython } = require('./enhanced/linux_python.cjs');
const networkCheck = require('./enhanced/network_check.cjs');
const { cleanAfterExit } = require('./enhanced/partial_files.cjs');
// GarlicTransfer Enhanced: activity log on disk (enhanced/session_log.cjs).
let sessionLog = null;
let windowTracker = null;
const { installPrivateDialogs } = require('./enhanced/private_dialogs.cjs');
const { createTempSession } = require('./enhanced/temp_session.cjs');
const { setTemporaryRoot, childEnv } = require('./enhanced/child_env.cjs');
const { createHistoryStore, createTransferWatch } = require('./enhanced/transfer_watch.cjs');
const { buildBugReport, summaryText } = require('./enhanced/bug_report.cjs');
const { createSaveEditors, registerSaveEditors } = require('./enhanced/save_editors.cjs');
const { checkSavesFolder } = require('./enhanced/saves_folder.cjs');
const { classifyDroppedItem } = require('./enhanced/dropped_item.cjs');
const { buildBackup, readBackup } = require('./enhanced/settings_backup.cjs');
const { createStatusReader, createStatusWatch } = require('./enhanced/garlic_status.cjs');
const { createAccountReader, createPriorityWindow } = require('./enhanced/priority_queue.cjs');
const freeQueue = require('./enhanced/free_queue.cjs');
const { checkLocalOracle } = require('./enhanced/local_oracle_check.cjs');
registerSkinScheme(protocol);
// Function = First Launch Import
// Bring settings, account names and pairings over from an installed official
// GarlicTransfer, before anything below reads them.
let upstreamImport = null;
if (app.isPackaged) {
  try {
    upstreamImport = importUpstreamData({
      userData: app.getPath('userData'),
      upstreamUserData: PROJECT.upstreamUserDataNames.map(name => path.join(app.getPath('appData'), name)),
      moveStorage: legacyDownloads ? [legacyDownloads, defaultDownloads] : null,
    });
  } catch (error) {
    upstreamImport = { error: error.message };
  }
}
let window;
let interfaceLanguage = 'en';
let active = null;
let networkChangePending = false;
let oracleRelay = null;
let confirmationPending = false;
let deviceAuthorizationPending = false;
const localPcRoot = path.join(app.getPath('userData'), 'local-pc');
const accountStore = new AccountStore(path.join(app.getPath('userData'), 'account-list.json'));
const pcStore = new LocalPcStore({
  persistState: false,
  canonicalAccountsOnly: true,
  backupRoot: path.join(localPcRoot, 'backups'),
  onWarning: message => send('log', { message: `[storage] ${message}` }),
});
const localFolder = new LocalFolderStore({
  backupRoot: path.join(localPcRoot, 'local-folder-backups'),
  onWarning: message => send('log', { message: `[storage] ${message}` }),
  inspectInputs: (inputs, options) => inspectInputs(inputs, { ...options, python: pythonBin(), resourceRoot, workDir }),
  inspectArchives: (inputs, options) => inspectArchives(inputs, { ...options, python: pythonBin(), resourceRoot, workDir }),
});
let storageQueue = Promise.resolve(), storageOperations = 0;

// Function = Storage Root
function configuredStorageRoot(settings = loadSettings()) {
  if (typeof settings?.output !== 'string' || !settings.output.trim()) throw new Error('Choose Save storage first.');
  return path.resolve(settings.output);
}

// Function = Storage Paths
async function syncStorageRoot() {
  const libraryRoot = configuredStorageRoot();
  await fs.promises.mkdir(libraryRoot, { recursive: true });
  if (fs.lstatSync(libraryRoot).isSymbolicLink()) throw new Error('Linked save storage is not supported.');
  const root = path.join(await fs.promises.realpath(libraryRoot), 'Saves');
  await fs.promises.mkdir(root, { recursive: true });
  if (fs.lstatSync(root).isSymbolicLink()) throw new Error('Linked save storage is not supported.');
  const current = await pcStore.status();
  if (current.root !== root) await pcStore.setRoot(root, { inventory: false });
  return { libraryRoot: path.dirname(root), root };
}

// Function = Storage Check
function runStorageCommand(command, libraryRoot, ...args) {
  return new Promise((resolve, reject) => {
    const child = spawn(pythonBin(), ['-m', 'poc.dt_storage', command, libraryRoot, ...args],
      { cwd: workDir, env: { ...childEnv(), PYTHONPATH: resourceRoot } });
    let output = '';
    child.stdout.on('data', data => { output += data; });
    child.stderr.on('data', data => { output += data; });
    child.on('error', reject);
    child.on('close', code => {
      if (code !== 0) return reject(new Error(output.trim() || 'Could not validate Save storage.'));
      try { resolve(JSON.parse(output.trim().split('\n').pop())); }
      catch (error) { reject(error); }
    });
  });
}

// Function = Storage Access
function withStorage(action, entryId, expectedRoot) {
  storageOperations++;
  const result = storageQueue.then(async () => {
    const paths = await syncStorageRoot();
    if (expectedRoot && path.resolve(expectedRoot) !== paths.root) throw new Error('Save storage changed. Refresh the library.');
    if (entryId !== undefined) {
      if (String(entryId).startsWith('LocalFolder/')) {
        await localFolder.folder(paths.libraryRoot);
        await localFolder.validate(entryId);
      }
      else await runStorageCommand('validate', paths.libraryRoot, String(entryId));
    }
    return action(paths);
  }).catch(error => {
    if (typeof error?.message === 'string') error.message = storageMessage(error.message);
    throw error;
  }).finally(() => { storageOperations--; });
  storageQueue = result.catch(() => {});
  return result;
}

// Function = Storage Message
function storageMessage(message) {
  return String(message).replace(/Local PC(?: saves)? folder/g, 'Save storage').replace(/Local PC save/g, 'stored save')
    .replace(/Choose it again\./g, 'Choose Save storage again.').replace(/Choose the destination again\./g, 'Refresh the library.');
}

// Function = Storage Inventory
function storageInventory() {
  return withStorage(async paths => {
    const [inventory, validated, local] = await Promise.all([
      pcStore.inventory(), runStorageCommand('inventory', paths.libraryRoot),
      localFolder.inventory(paths.libraryRoot).catch(error => ({ entries: [], warnings: [`Could not read LocalFolder: ${error.message}`] })),
    ]);
    const allowed = new Set(validated.entryIds || []);
    const entries = inventory.entries.filter(entry => allowed.has(entry.id)).map(entry => ({ ...entry,
      name: titleName(entry.title), accountId: entry.owner, storage: true, storageRoot: paths.root,
      libraryRoot: paths.libraryRoot, kind: 'save', downloaded: true }));
    entries.push(...local.entries.map(entry => ({ ...entry, storageRoot: paths.root, libraryRoot: paths.libraryRoot,
      name: entry.titleId ? titleName(entry.titleId) : entry.name })));
    const owners = new Set(entries.map(entry => entry.owner));
    const names = new Map((await accountStore.getState()).accounts.map(account => [account.id, account.name]));
    return { ...inventory, ...paths, active: true, entries,
      users: [...inventory.users.filter(user => owners.has(user.id)).map(user => ({ ...user, name: names.get(user.id) || user.name })),
        { id: 'localfolder', name: 'LocalFolder' }],
      warnings: [...(inventory.warnings || []), ...(validated.warnings || []), ...(local.warnings || [])].map(storageMessage) };
  });
}
const localHelper = new LocalHelper({
  elfPath: localWorkerElf,
  onLog: message => send('log', { message }),
});
let closeServicesTask;
const downloadSessions = new Set();

// Function = Local Shutdown
function closeLocalServices() {
  if (!closeServicesTask) closeServicesTask = (async () => {
    stopActive();
    await stopSaveJobs();
    await storageQueue;
    await localHelper.shutdown();
    await Promise.all([...downloadSessions].map(session => session.downloadCleanup));
  })();
  return closeServicesTask;
}

function send(type, detail = {}) {
  if (type === 'entries' && Array.isArray(detail.entries)) {
    detail = {
      ...detail,
      entries: detail.entries.map((entry) => ({ ...entry, name: titleName(entry.title) })),
    };
  }
  transferWatch.event(type, detail);
  sessionLog?.write(type, detail);
  if (window && !window.isDestroyed() && !window.webContents.isDestroyed()) {
    window.webContents.send('transfer:event', { type, ...detail });
  }
}

// GarlicTransfer Enhanced: transfer history, taskbar progress and the
// notification at the end of a transfer (enhanced/transfer_watch.cjs).
const transferHistory = createHistoryStore(path.join(app.getPath('userData'), 'transfer-history.json'));
const transferWatch = createTransferWatch({
  history: transferHistory,
  window: () => window,
  t: value => i18n.t(value),
  notify: ({ title, body }) => {
    if (Notification.isSupported()) new Notification({ title, body, silent: false }).show();
  },
  onError: error => console.warn(`[history] ${error.message}`),
  // GarlicTransfer Enhanced 0.5.0: one closing line per transfer in the log.
  onSummary: (_entry, line) => setImmediate(() => send('log', { message: line })),
});

// Function = Oracle Wait
// GarlicTransfer Enhanced 0.5.0: minutes to wait for GarlicSaves (Settings →
// Oracle, 10 to 60, 30 by default), also used for the pairing window.
function oracleWaitSeconds(options) {
  const minutes = Number(options?.oracleWaitMinutes);
  return (Number.isFinite(minutes) && minutes >= 5 && minutes <= 60 ? Math.round(minutes) : 30) * 60;
}

// Function = Pair Wait
// GarlicTransfer Enhanced 0.5.5: the pairing window (Settings → Oracle,
// 5 to 30 minutes, 5 by default). The GarlicSaves keys of a pairing wait in
// the same queue, so the relay waits as long.
function pairWaitSeconds(options) {
  const minutes = Number(options?.pairWaitMinutes);
  return (Number.isFinite(minutes) && minutes >= 1 && minutes <= 30 ? Math.round(minutes) : 5) * 60;
}

function stopOracle() {
  stopRemoteOracle(oracleRelay);
  oracleRelay = null;
}

const FINAL_ORACLE_CODES = new Set(['FREE_QUEUE_SUSPENDED', 'FREE_DAILY_LIMIT']);

async function ensureOracle(options, session) {
  process.env.GTE_ORACLE_WAIT_SECONDS = String(oracleWaitSeconds(options));
  if (options.useRemoteOracle) {
    if (!options.workerKey) {
      if (window && !window.isDestroyed()) window.webContents.send('device:event', { type: 'required' });
      throw new Error('Authorize the app first!');
    }
    // GarlicTransfer Enhanced 0.5.1: a suspended GarlicSaves free queue stops
    // the transfer before the PS5 session opens (Priority Queue members go on).
    if ((await freeQueueGate.check()).suspended) {
      send('log', { message: `[oracle] ${freeQueue.SUSPENDED}` });
      throw Object.assign(new Error(freeQueue.SUSPENDED), { code: 'FREE_QUEUE_SUSPENDED' });
    }
    const relay = await startRemoteOracle({
      serverUrl: options.serverUrl,
      workerKey: options.workerKey,
      proxyUrl: options.proxyUrl,
      waitMs: oracleWaitSeconds(options) * 1000,
      retry: { freeQueueSuspended: async () => (await freeQueueGate.check()).suspended },
      onLog: (message) => { if (!session || active === session) send('log', { message }); },
      // GarlicTransfer Enhanced 0.6.0: pairing asks the oracle again after a
      // passing error; a refusal that will not change today ends it at once.
      onFailure: (error) => {
        if (session?.kind === 'pair' && active === session && FINAL_ORACLE_CODES.has(error.code)) finish(error, session);
      },
    });
    if (session && active !== session) { stopRemoteOracle(relay); return; }
    oracleRelay = relay;
    options.oracleHost = '127.0.0.1';
    options.oraclePort = oracleRelay.port;
    send('log', { message: `[oracle] using volunteer workers through ${options.serverUrl}` });
    return;
  }

  const host = options.oracleHost;
  const port = Number(options.oraclePort || 9022);
  await localHelper.ensureTransfer(host, port);
  send('log', { message: `[oracle] using ${host}:${port}` });
}

// Function = Upload Cleanup
function releaseUploadSession(session) {
  if (!session || !session.releaseStage || session.preparing ||
      (session.process && !session.processClosed) || (session.metadataProcess && !session.metadataClosed)) return;
  const release = session.releaseStage;
  session.releaseStage = null;
  release().catch(error => send('log', { message: `[local] Upload cleanup: ${error.message}` }));
}

function stopActive() {
  const session = active;
  active = null;
  if (session) session.canceled = true;
  if (session && session.powerTimer) clearTimeout(session.powerTimer);
  if (session && session.finishTimer) clearTimeout(session.finishTimer);
  if (session && session.watch) session.watch.stop();
  if (session && session.metadataProcess && !session.metadataClosed) session.metadataProcess.kill();
  if (session && session.process && session.process.exitCode === null) {
    if (session.kind === 'upload' && session.process.stdin.writable) session.process.stdin.end();
    session.process.kill();
  }
  // GarlicTransfer Enhanced: a download stopped in the middle leaves no .part
  // file behind (enhanced/partial_files.cjs).
  if (session && session.kind === 'download' && !session.completed && session.output) {
    cleanAfterExit(session.process, session.output,
      count => send('log', { message: `[download] Removed ${count} unfinished file(s) of the stopped download.` }));
  }
  releaseUploadSession(session);
  stopOracle();
}

// GarlicTransfer Enhanced: every temporary file of this run lives in one
// session folder, removed at quit; leftovers of earlier runs are removed at the
// next start (enhanced/temp_session.cjs). Python and Node temporary files go
// there too through TMP/TEMP/TMPDIR.
const systemTemp = app.getPath('temp');
const tempSession = createTempSession({ base: systemTemp, productName: PROJECT.productName });
// Python backends get TMP/TEMP/TMPDIR pointing at it (enhanced/child_env.cjs);
// the app's own process.env stays as it is.
setTemporaryRoot(() => tempSession.ensure());

// Function = Download Staging
function createDownloadSession(session) {
  session.downloadRoot = fs.mkdtempSync(path.join(tempSession.dir('downloads'), 'download-'));
  session.downloadCleanup = new Promise(resolve => { session.resolveDownloadCleanup = resolve; });
  downloadSessions.add(session);
  return session.downloadRoot;
}

// Function = Download Cleanup
function releaseDownloadSession(session) {
  if (!session.downloadRoot || session.downloadReleasing) return;
  session.downloadReleasing = true;
  fs.promises.rm(session.downloadRoot, { recursive: true, force: true, maxRetries: 3, retryDelay: 50 })
    .catch(error => send('log', { message: `[local] Download cleanup: ${error.message}` }))
    .finally(() => {
      downloadSessions.delete(session);
      session.resolveDownloadCleanup();
    });
}

// Keep the storage choice stable during a transfer: a change made while one
// runs applies when it ends (applyRememberPairing in finish()).
let rememberPairing = loadSettings()?.rememberPairing !== false;
let pendingRememberPairing = null;
let pairingSessionDirectory;

function pairingSessionRoot() {
  if (rememberPairing) return app.getPath('userData');
  pairingSessionDirectory ??= fs.mkdtempSync(path.join(tempSession.dir('pairing'), 'pairing-'));
  return pairingSessionDirectory;
}

// Function = Apply Remember Pairing
// Turning the option on keeps the pairings made during this session.
function applyRememberPairing(enabled) {
  if (active) {
    pendingRememberPairing = enabled;
    return;
  }
  pendingRememberPairing = null;
  if (enabled && !rememberPairing && pairingSessionDirectory) {
    try {
      keepSessionPairings(pairingSessionDirectory, app.getPath('userData'));
    } catch (error) {
      send('log', { message: `[pairing] Could not keep this session's pairing: ${error.message}` });
    }
  }
  rememberPairing = enabled;
}

// Function = Transfer Guard
function requireTransferAvailable() {
  requireStableNetwork();
  // GarlicTransfer Enhanced: an upload whose saves are already sent only
  // waits for the PS5 to reconnect. Close it instead of refusing the new
  // transfer with "another transfer is already running".
  if (active && active.kind === 'upload' && active.transferFinished && !active.rebootRequested) {
    send('log', { message: '[upload] Closed the previous upload session: its saves were already sent.' });
    active.completed = true;
    stopActive();
  }
  if (active) throw new Error('Another transfer is still running. Wait for it to finish, or click Cancel.');
  if (hasActiveSaveJob()) throw new Error('Finish the current save operation first.');
  if (storageOperations) throw new Error('Finish the current save storage operation first.');
}

// Function = Adapter Guard
function requireStableNetwork() {
  if (networkChangePending) throw new Error('Wait for the network settings change to finish.');
}

function startDownload(options) {
  requireTransferAvailable();
  options = { ...options };
  delete options._downloadSessionRoot;
  if (options.consoleManifest) {
    const libraryRoot = options.libraryRoot || options.profileRoot;
    if (typeof libraryRoot !== 'string' || !libraryRoot.trim()) throw new Error('Choose the saves library folder.');
    options = { ...options, libraryRoot: path.resolve(libraryRoot),
      output: consoleProfilePath(path.resolve(libraryRoot), options.hostId) };
  }
  // The renderer never chooses a local credential file. Resolve it only from
  // the console identity reported by discovery, inside the main process.
  delete options.approvalPrefixPath;
  let paired = null;
  if (options.hostId && options.systemVersion) {
    paired = existingPairingPrefix(pairingSessionRoot(), options);
    if (paired) options.approvalPrefixPath = paired;
  }
  if (!String(options.accountId || '').trim() && !paired) {
    startPairing(options);
    return;
  }
  const pairingOptions = { ...options };
  delete pairingOptions.approvalPrefixPath;
  const session = { kind: 'download', completed: false, awaitingSelection: false, process: null,
    backendError: '', refusedPairing: null, output: options.output };
  active = session;
  transferWatch.begin('download', { consoleName: options.historyConsole });
  (async () => {
    await ensureOracle(options, session);
    if (active !== session) return;
    const environment = { ...childEnv(), PYTHONPATH: resourceRoot };
    delete environment.DT_DOWNLOAD_SESSION_ROOT;
    if (options.consoleManifest) environment.DT_DOWNLOAD_SESSION_ROOT = createDownloadSession(session);
    const child = spawn(pythonBin(), ['-u', '-m', 'poc.dt_backend', 'download', '-'], {
      cwd: workDir,
      env: environment,
    });
    session.process = child;
    let buffer = '';
    child.stdout.on('data', (chunk) => {
      buffer += chunk;
      while (active === session && buffer.includes('\n')) {
        const index = buffer.indexOf('\n');
        const line = buffer.slice(0, index);
        buffer = buffer.slice(index + 1);
        if (!line.trim()) continue;
        try {
          const event = JSON.parse(line);
          if (event.type === 'done') session.completed = true;
          if (event.type === 'ready') session.awaitingSelection = true;
          // Report the backend's own error once the process ends, instead of
          // a bare "exited with status 1".
          if (event.type === 'error') {
            session.backendError = String(event.message || '');
            continue;
          }
          if (event.type === 'pairingRejected') {
            session.refusedPairing = setAsideRefusedPairing(options.approvalPrefixPath);
            send('log', { message: '[pairing] The PS5 refused the saved pairing. It has been forgotten.' });
            continue;
          }
          send(event.type, event);
        } catch {
          send('log', { message: line });
        }
      }
    });
    child.stderr.on('data', (data) => {
      const text = String(data).trim();
      if (active === session && text) send('log', { message: text });
    });
    child.on('error', (error) => finish(error, session));
    child.on('close', (code) => {
      releaseDownloadSession(session);
      if (active === session && !session.completed && code !== 0) {
        const detail = session.backendError || `The download stopped unexpectedly (code ${code}).`;
        finish(new Error(detail), session);
        // A refused saved pairing: pair again right away.
        if (session.refusedPairing && !active) {
          try {
            startPairing(pairingOptions);
          } catch (error) {
            send('log', { message: `[pairing] Pair this PS5 again: ${error.message}` });
          }
        }
      } else {
        finish(undefined, session);
      }
    });
    child.stdin.on?.('error', error => finish(error, session));
    child.stdin.write(`${JSON.stringify(options)}\n`);
  })().catch((error) => {
    if (!session.process) releaseDownloadSession(session);
    finish(error, session);
  });
}

function startPairing(options) {
  requireTransferAvailable();
  if (net.isIP(options.clientHost) !== 4) throw new Error('Discover and select a PS5 IPv4 address first');
  const prefixPath = pairingPrefixPath(pairingSessionRoot(), options);
  fs.mkdirSync(path.dirname(prefixPath), { recursive: true, mode: 0o700 });
  active = { kind: 'pair', completed: false, process: null };
  const session = active;
  send('pairingStarted');
  (async () => {
    // GarlicTransfer Enhanced 0.5.6: ensureOracle() writes the oracle it
    // chose (the GarlicSaves relay on 127.0.0.1, or the local oracle) into
    // these options; pairing must send that one to Python, not the local
    // oracle IP from Settings.
    const oracleOptions = { ...options, oracleWaitMinutes: Math.max(pairWaitSeconds(options) / 60, 5) };
    await ensureOracle(oracleOptions, session);
    if (active !== session) {
      if (!active) stopOracle();
      return;
    }
    const python = pythonBin();
    let command = python;
    let args = ['-u', '-m', 'poc.dt_pair', '-'];
    let environment = { ...childEnv(), PYTHONPATH: resourceRoot };
    if (process.platform === 'linux' && process.getuid() !== 0) {
      command = 'pkexec';
      args = [
        '/usr/bin/env',
        `DT_PAIRING_UID=${process.getuid()}`, `DT_PAIRING_GID=${process.getgid()}`,
        python, '-u', '-c',
        `import sys, runpy; sys.path.insert(0, ${JSON.stringify(resourceRoot)}); sys.argv = ['poc.dt_pair', '-']; runpy.run_module('poc.dt_pair', run_name='__main__')`,
      ];
      environment = process.env;
    }
    const child = spawn(command, args, {
      cwd: workDir,
      env: environment,
    });
    session.process = child;
    child.stdin.end(`${JSON.stringify({
      ps5Ip: options.clientHost,
      hostId: options.hostId,
      systemVersion: options.systemVersion,
      oracleHost: oracleOptions.oracleHost,
      oraclePort: Number(oracleOptions.oraclePort || 9022),
      prefixPath,
      duration: pairWaitSeconds(options),
    })}\n`);
    let buffer = '';
    child.stdout.on('data', (chunk) => {
      buffer += chunk;
      while (active === session && buffer.includes('\n')) {
        const index = buffer.indexOf('\n');
        const line = buffer.slice(0, index);
        buffer = buffer.slice(index + 1);
        try {
          const event = JSON.parse(line);
          if (event.type === 'status') send('status', { message: String(event.message || '') });
          if (event.type === 'error') session.error = String(event.message || 'Pairing failed');
          if (event.type === 'paired') {
            if (!existingPairingPrefix(pairingSessionRoot(), options)) {
              session.error = 'Pairing helper did not save a valid identifier';
            } else {
              session.completed = true;
            }
          }
        } catch {
          // Do not forward unrecognized helper output; it could contain request data.
          session.error = 'Pairing helper sent an unreadable response';
        }
      }
    });
    child.stderr.on('data', (data) => {
      if (active !== session) return;
      send('log', { message: `[helper] ${String(data).trim()}` });
      session.error ||= 'Pairing helper failed';
    });
    child.on('error', (error) => {
      if (active === session) finish(error, session);
    });
    child.on('close', (code) => {
      if (active !== session) return;
      if (!session.completed || code !== 0) finish(new Error(session.error || `Pairing exited with status ${code}`), session);
      else {
        finish(undefined, session);
        send('paired', { message: rememberPairing
          ? 'Pairing saved for this PS5. Return to its home screen, then browse saves.'
          : 'PS5 paired for this session. Return to its home screen, then browse saves.' });
      }
    });
  })().catch((error) => {
    if (active === session) finish(error, session);
  });
}

// Function = Real Consoles
function withoutEmulatedConsoles(consoles) {
  const { isEmulatedConsole } = require('./console_info.js');
  return consoles.filter(console => !isEmulatedConsole(console));
}

// Function = Run Discovery
// Runs a discovery module of poc/ and returns the consoles it printed.
function runDiscovery(args) {
  return new Promise((resolve, reject) => {
    const child = spawn(pythonBin(), args, { cwd: workDir, env: { ...childEnv(), PYTHONPATH: resourceRoot } });
    let buffer = '';
    child.stdout.on('data', (data) => { buffer += data; });
    child.stderr.on('data', (data) => { buffer += data; });
    child.on('error', reject);
    child.on('close', (code) => {
      if (code !== 0) return reject(new Error(buffer.trim() || 'console discovery failed'));
      try {
        resolve(JSON.parse(buffer).consoles || []);
      } catch (error) {
        reject(error);
      }
    });
  });
}

function getConsoles(options) {
  return (async () => {
    const { discoveryRoutes, sweepCards } = require('./discovery.cjs');
    const routes = net.isIP(options.targetHost) === 4
      ? [{ bind: '', target: options.targetHost }]
      : discoveryRoutes();
    const port = String(Number(options.discoveryPort) || 1006);
    let found = await runDiscovery(['-m', 'poc.dt_discovery', '--routes', JSON.stringify(routes), '--port', port]);
    // GarlicTransfer Enhanced 0.5.0: no answer to the broadcast (some routers
    // drop it): ask each address of the PC's subnet once.
    if (!withoutEmulatedConsoles(found).length && net.isIP(options.targetHost) !== 4) {
      const cards = sweepCards();
      if (cards.length) {
        send('log', { message: '[discovery] No PS5 answered the network-wide search; asking each address of this network.' });
        found = await runDiscovery(['-m', 'poc.dt_sweep', '--cards', JSON.stringify(cards), '--port', port]);
        if (withoutEmulatedConsoles(found).length) send('log', { message: '[discovery] Found by asking each address: the router drops network-wide searches.' });
      }
    }
    // GarlicTransfer Enhanced: hide the consoles this app (or another
    // GarlicTransfer) emulates for Data Transfer and pairing.
    const consoles = withoutEmulatedConsoles(found);
    const selectedId = String(options.hostId || '').trim().toUpperCase();
    const namedConsoles = consoles.map(console => typeof options.profileId === 'string' && selectedId
      && typeof console.hostId === 'string' && console.hostId.trim().toUpperCase() === selectedId
      ? { ...console, profileId: options.profileId } : console);
    try {
      await recordConsoleNames(options.profileRoot || options.output, namedConsoles);
    } catch (error) {
      send('log', { message: `[discovery] Consoles found, but their names could not be saved: ${error.message}` });
    }
    return consoles;
  })();
}

function getUsers(metadataPath) {
  const manifest = consoleManifest(metadataPath);
  if (manifest) return runConsoleInventory('users', manifest.path).then(result => result.users || []);
  metadataPath = resolveMetadata(metadataPath, path.dirname(metadataPath));
  if (!fs.existsSync(metadataPath)) return Promise.reject(new Error('Browse the console to obtain user metadata.'));
  return new Promise((resolve, reject) => {
    const child = spawn(pythonBin(), ['-m', 'poc.dt_backend', 'users', metadataPath], { cwd: workDir, env: { ...childEnv(), PYTHONPATH: resourceRoot } });
    let buffer = '';
    child.stdout.on('data', (data) => { buffer += data; });
    child.stderr.on('data', (data) => { buffer += data; });
    child.on('error', reject);
    child.on('close', (code) => {
      if (code !== 0) return reject(new Error(buffer.trim() || 'could not read metadata users'));
      try {
        const event = JSON.parse(buffer.trim().split('\n').pop());
        resolve(event.users || []);
      } catch (error) {
        reject(error);
      }
    });
  });
}

// Read upload inventory.
function getInventory(metadataPath) {
  const request = metadataPath && typeof metadataPath === 'object' ? metadataPath : null;
  const selected = request ? request.metadata : metadataPath;
  if (typeof selected !== 'string' || !selected) return Promise.reject(new Error('Browse the receiving PS5 to save its console profile.'));
  const manifest = consoleManifest(selected);
  if (manifest && request?.storage) return Promise.all([runConsoleInventory('users', manifest.path), storageInventory()])
    .then(([profile, inventory]) => ({ users: profile.users || [], entries: inventory.entries.filter(entry => entry.localSource !== 'localfolder'), warnings: inventory.warnings,
      root: inventory.root, libraryRoot: inventory.libraryRoot }));
  if (manifest) return runConsoleInventory('inventory', manifest.path, request?.assets).then(result => ({ ...result,
    entries: (result.entries || []).map(entry => ({ ...entry, name: titleName(entry.title) })) }));
  metadataPath = selected;
  metadataPath = resolveMetadata(metadataPath, path.dirname(metadataPath));
  return new Promise((resolve, reject) => {
    const child = spawn(pythonBin(), ['-m', 'poc.dt_backend', 'inventory', metadataPath], { cwd: workDir, env: { ...childEnv(), PYTHONPATH: resourceRoot } });
    let buffer = '';
    child.stdout.on('data', (data) => { buffer += data; });
    child.stderr.on('data', (data) => { buffer += data; });
    child.on('error', reject);
    child.on('close', (code) => {
      if (code !== 0) return reject(new Error(buffer.trim() || 'could not read metadata inventory'));
      try {
        const event = JSON.parse(buffer.trim().split('\n').pop());
        resolve({
          users: event.users || [],
          entries: (event.entries || []).map((entry) => ({ ...entry, name: titleName(entry.title) })),
        });
      } catch (error) {
        reject(error);
      }
    });
  });
}

// Function = Console Inventory
function runConsoleInventory(command, manifest, assets) {
  return new Promise((resolve, reject) => {
    const args = ['-m', 'poc.dt_console_manifest', command, manifest];
    if (assets) args.push('--assets', assets);
    const child = spawn(pythonBin(), args, { cwd: workDir, env: { ...childEnv(), PYTHONPATH: resourceRoot } });
    let output = '';
    child.stdout.on('data', data => { output += data; });
    child.stderr.on('data', data => { output += data; });
    child.on('error', reject);
    child.on('close', code => {
      if (code !== 0) return reject(new Error(output.trim() || 'Could not read the console profile.'));
      try { resolve(JSON.parse(output.trim().split('\n').pop())); }
      catch (error) { reject(error); }
    });
  });
}

function runLocalSaveOperation(command, args) {
  return new Promise((resolve, reject) => {
    const child = spawn(pythonBin(), ['-m', 'poc.dt_local_saves', command, ...args], {
      cwd: workDir,
      env: { ...childEnv(), PYTHONPATH: resourceRoot },
    });
    let output = '';
    child.stdout.on('data', (data) => { output += data; });
    child.stderr.on('data', (data) => { output += data; });
    child.on('error', reject);
    child.on('close', (code) => {
      if (code !== 0) return reject(new Error(output.trim() || `local save ${command} failed`));
      try {
        const result = JSON.parse(output.trim().split('\n').pop());
        if (command === 'list' && Array.isArray(result.entries)) {
          result.entries = result.entries.map((entry) => ({ ...entry, name: titleName(entry.title) }));
        }
        resolve(result);
      } catch (error) {
        reject(error);
      }
    });
  });
}

// Function = Upload Stage
function createUploadStage(session) {
  if (!session) throw new Error('An upload session is required.');
  const stage = fs.mkdtempSync(path.join(tempSession.dir('uploads'), 'upload-'));
  const releasePrevious = session.releaseStage;
  session.releaseStage = async () => {
    try { await fs.promises.rm(stage, { recursive: true, force: true }); }
    finally { if (releasePrevious) await releasePrevious(); }
  };
  return stage;
}

// Function = Upload Metadata
function createMetadata(options, session) {
  if (Array.isArray(options.entryIds) && options.entryIds.some(id => String(id).startsWith('LocalFolder/'))) {
    throw new Error('Decrypt and resign LocalFolder saves to an account before uploading.');
  }
  if (options.storage) {
    const libraryRoot = fs.realpathSync(configuredStorageRoot());
    const root = path.join(libraryRoot, 'Saves');
    const selectedLibrary = options.libraryRoot || options.profileRoot;
    if (typeof selectedLibrary !== 'string' || fs.realpathSync(selectedLibrary) !== libraryRoot
        || typeof options.storageRoot !== 'string' || fs.realpathSync(options.storageRoot) !== root
        || typeof options.assets !== 'string' || fs.realpathSync(options.assets) !== root) {
      throw new Error('Save storage changed. Refresh the library before uploading.');
    }
    options.libraryRoot = libraryRoot;
    options.assets = root;
  }
  options.metadata = resolveMetadata(options.metadata, options.output);
  const receivingManifest = consoleManifest(options.metadata);
  if (options.consoleManifest && !receivingManifest) throw new Error('Browse the receiving PS5 to save its console profile before uploading.');
  if (receivingManifest && String(options.hostId || '').toUpperCase() !== receivingManifest.document.consoleId.toUpperCase()) {
    throw new Error('The saved console profile does not match the receiving PS5. Select the console again.');
  }
  return new Promise((resolve, reject) => {
    const stage = receivingManifest ? createUploadStage(session) : null;
    const destination = stage || metadataPath(options.output);
    fs.mkdirSync(destination, { recursive: true });
    const generatedMetadata = path.join(destination, 'generated-metadata.db');
    const generatedManifest = path.join(destination, 'generated-upload-manifest.json');
    const generatedRegistry = stage ? path.join(stage, 'user-registry.json') : null;
    const generatedAssets = stage ? path.join(stage, 'assets') : null;
    if (!stage && options.uploadKind === 'external') options.assets = otherDataPath(options.output, `external-save-${Date.now()}`);
    const args = [
      '-m', 'poc.dt_metadata',
      '--output', generatedMetadata,
      '--user-id', options.userId,
      '--assets', options.assets,
      '--user-name', options.userName || 'user',
      '--manifest-output', generatedManifest,
    ];
    const sourceMetadata = resolveMetadata(options.metadata, options.output);
    if (stage) {
      if (options.uploadKind === 'other') throw new Error('Console manifests currently support save uploads.');
      args.push('--console-manifest', receivingManifest.path,
        '--registry-output', generatedRegistry, '--payload-output', generatedAssets);
      if (options.uploadKind === 'external') {
        args.push('--external-image', options.externalImage, '--title-id', options.titleId || '');
        if (options.externalAccountId) args.push('--external-account-id', String(options.externalAccountId));
      }
    } else if (options.uploadKind === 'external') {
      args.push('--external-image', options.externalImage, '--title-id', options.titleId || '', '--source', sourceMetadata);
    } else if (options.uploadKind === 'other') {
      args.push('--other', '--source', sourceMetadata);
    } else {
      args.push('--source', sourceMetadata);
      if (options.serverUrl) args.push('--server-url', options.serverUrl);
      if (options.workerKey) args.push('--worker-key', options.workerKey);
    }
    const entryIds = Array.isArray(options.entryIds) ? options.entryIds : [];
    if (options.storage) {
      if (!stage || options.uploadKind === 'external' || options.uploadKind === 'other') throw new Error('Select shared storage saves separately from external files.');
      const libraryRoot = options.libraryRoot;
      const selection = path.join(stage, 'storage-selection.json');
      fs.writeFileSync(selection, JSON.stringify(entryIds), { mode: 0o600, flag: 'wx' });
      args.push('--storage-root', libraryRoot, '--storage-selection', selection);
    } else {
      for (const entryId of entryIds) args.push('--entry-id', String(entryId));
    }
    const child = spawn(pythonBin(), args, { cwd: workDir, env: { ...childEnv(), PYTHONPATH: resourceRoot } });
    if (session) session.metadataProcess = child;
    let output = '';
    child.stdout.on('data', (data) => { output += data; });
    child.stderr.on('data', (data) => { output += data; });
    child.on('error', reject);
    child.on('close', (code) => {
      if (session) { session.metadataClosed = true; releaseUploadSession(session); }
      if (session && active !== session) return reject(new Error('Upload canceled.'));
      if (code !== 0) return reject(new Error(output.trim() || 'metadata generation failed'));
      options.metadata = generatedMetadata;
      options.uploadManifest = generatedManifest;
      if (stage) {
        options.assets = generatedAssets;
        options.userRegistry = generatedRegistry;
        options.transferLog = path.join(stage, 'dt-source.log');
      }
      send('log', { message: `[metadata] generated ${options.metadata} for ${entryIds.length || 1} save(s)` });
      resolve();
    });
  });
}

// How long an upload waits for the PS5 to reconnect once the saves are sent.
const UPLOAD_CLOSE_WAIT_MS = 45 * 1000;
const UPLOAD_REBOOT_WAIT_MS = 4 * 60 * 1000;
// Upload watchdog texts (enhanced/upload_watch.cjs).
const UPLOAD_STALLED = 'The PS5 has not answered for a minute. If it asks you to confirm the copy, confirm on the PS5. If it shows an error, or this save is already on the PS5, click Cancel.';
const UPLOAD_STOPPED = 'The PS5 stopped answering before any save data was sent.';
const UPLOAD_CLOSED_AFTER_POWER = 'The PS5 ended Data Transfer right after the power button step, before asking for any save (connection closed after 0/24 bytes).';

function startUpload(options) {
  requireTransferAvailable();
  const session = { kind: 'upload', completed: false, process: null, preparing: true };
  active = session;
  const saveNames = (Array.isArray(options.historyTitles) ? options.historyTitles : []).slice(0, 50)
    .map(id => String(id)).map(id => (/^[A-Z]{4}\d{5}$/i.test(id) ? `${titleName(id)} (${id.toUpperCase()})` : id));
  transferWatch.begin('upload', { names: saveNames, count: Array.isArray(options.entryIds) ? options.entryIds.length || 1 : 1,
    consoleName: options.historyConsole, userName: options.userName,
    entryIds: options.uploadKind === 'save' ? options.entryIds : [], storage: options.storage === true,
    queue: options.historyQueue || null });
  (async () => {
    await createMetadata(options, session);
    if (active !== session) return;
    await ensureOracle(options, session);
    if (active !== session) return;
    const prefixPath = pairingPrefixPath(pairingSessionRoot(), options);
    fs.mkdirSync(path.dirname(prefixPath), { recursive: true, mode: 0o700 });
    const sourceEnvironment = {
      DT_METADATA: path.resolve(options.metadata),
      DT_ASSETS: path.resolve(options.assets),
      DT_MANIFEST: path.resolve(options.uploadManifest),
      DT_USER_REGISTRY: options.userRegistry || metadataPath(path.resolve(options.output), 'user-registry.json'),
      DT_UPLOAD_KIND: options.uploadKind || 'save',
      DT_LOG: options.transferLog || metadataPath(path.resolve(options.output), 'dt-source.log'),
      DT_PAIRING_PREFIX: prefixPath,
      DT_EXPECTED_HOST_ID: String(options.hostId),
      DT_EXIT_ON_EOF: '1',
      DT_AUTO_POWER: '1',
      DT_PORT: String(options.sourcePort || 1004),
      DT_DATA_PORT: String(options.dataPort || 1005),
      DT_DISCOVERY_PORT: String(options.discoveryPort || 1006),
      DT_HOST_NAME: String(options.uploadDisplayName || 'GarlicTransfer'),
      // ensureOracle() has already resolved these: for the volunteer oracle it
      // points at the local relay it just started, otherwise at the configured
      // console.  dt_source used to fall back to its own 192.168.0.125:9022
      // default, so upload could never derive keys off the developer's LAN.
      DT_ORACLE_HOST: String(options.oracleHost || '127.0.0.1'),
      DT_ORACLE_PORT: String(options.oraclePort || 9022),
    };
    if (process.platform !== 'win32') {
      sourceEnvironment.DT_PAIRING_UID = String(process.getuid());
      sourceEnvironment.DT_PAIRING_GID = String(process.getgid());
    }
    if (options.advertiseAddress) {
      sourceEnvironment.DT_ADVERTISE = String(options.advertiseAddress);
    }
    if (options.systemVersion) {
      sourceEnvironment.DT_SYSTEM_VERSION = String(options.systemVersion);
    }
    const needsRoot = process.platform === 'linux' && process.getuid() !== 0 &&
      [sourceEnvironment.DT_PORT, sourceEnvironment.DT_DATA_PORT, sourceEnvironment.DT_DISCOVERY_PORT]
        .some((port) => Number(port) < 1024);
    const python = pythonBin();
    let command = python;
    let args = ['-u', '-m', 'poc.dt_source'];
    let environment = { ...childEnv(), PYTHONPATH: resourceRoot, ...sourceEnvironment };
    if (needsRoot) {
      command = 'pkexec';
      args = [
        '/usr/bin/env', `PYTHONPATH=${resourceRoot}`,
        ...Object.entries(sourceEnvironment).map(([name, value]) => `${name}=${value}`),
        python, '-u', '-m', 'poc.dt_source',
      ];
      environment = process.env;
      send('log', { message: '[privilege] authenticate to bind Data Transfer ports 1004–1006' });
    }
    const child = spawn(command, args, { cwd: workDir, env: environment });
    session.process = child;
    // GarlicTransfer Enhanced: warn, then stop, when the PS5 goes silent
    // before any save data is sent (see enhanced/upload_watch.cjs).
    session.watch = createUploadWatch({
      busy: () => Boolean(oracleRelay && oracleRelay.sockets.size),
      onWarn: () => { if (active === session) send('status', { step: 3, message: UPLOAD_STALLED, level: 'warning' }); },
      onStop: () => finish(new Error(UPLOAD_STOPPED), session),
      stopMs: uploadStopMs(options.uploadStopMinutes),
    });
    let buffer = '';
    child.stdout.on('data', (chunk) => {
      buffer += chunk;
      while (active === session && buffer.includes('\n')) {
        const index = buffer.indexOf('\n');
        // Windows line ends and the "[dt] " prompt of dt_source's console
        // would otherwise give empty or wrongly tagged log lines.
        const line = buffer.slice(0, index).replace(/\r$/, '').replace(/^(?:\[dt\] )+(?=\[)/, '');
        buffer = buffer.slice(index + 1);
        if (!line.trim()) continue;
        send('log', { message: line });
        if (line.includes('[tcp] connection from') && !session.transferFinished && !session.rebootRequested) {
          session.watch.start();
        } else {
          session.watch.touch();
        }
        if (!session.powerAnnounced && line.includes("type 'power'")) {
          session.powerAnnounced = true;
          send('status', { step: 3, message: 'Sending the source power signal automatically in 1 second.' });
        }
        // The B3 command shows in more than one log line: one status is enough.
        if (!session.transferFinished && line.toLowerCase().includes('cmd=0xb3')) {
          session.transferFinished = true;
          session.watch.stop();
          send('status', { step: 3, message: 'Save data sent. Waiting for the console to disconnect.' });
        }
        if (!session.rebootRequested && line.toLowerCase().includes('response complete cmd=0xb0')) {
          session.rebootRequested = true;
          send('status', { step: 3, message: 'Reboot requested. Waiting for the console to reconnect for reboot authentication.' });
        }
        if (session.rebootRequested && !session.rebootAuthenticated && line.toLowerCase().includes('response complete cmd=0x93')) {
          session.rebootAuthenticated = true;
          send('status', { step: 3, message: 'Reboot authentication acknowledged. Finishing the transfer.' });
        }
        if (session.transferFinished && !session.rebootRequested && line.toLowerCase().includes('response complete cmd=0x94')) {
          session.completed = true;
          send('done', { message: 'Save upload completed. The client may reboot to finish.' });
          stopActive();
          return;
        }
        if (session.rebootAuthenticated && line.includes('[cmd] session ended:')) {
          session.completed = true;
          send('done', { message: 'Save upload and reboot authentication completed.' });
          stopActive();
          return;
        }
        // GarlicTransfer Enhanced: when the PS5 asked for the restart and
        // confirmed it before the save data arrived, nothing else comes once
        // the data session ends: finish now instead of waiting four minutes
        // (the person had to press Cancel).
        if (session.transferFinished && session.rebootAuthenticated && !session.completed
            && (line.includes('[data] session ended:') || line.includes('[tcp] waiting for the next command connection'))) {
          session.completed = true;
          send('done', { message: 'Save upload and reboot authentication completed.' });
          stopActive();
          return;
        }
        // GarlicTransfer Enhanced: after the saves are sent, the PS5 closes Data
        // Transfer and dt_source waits for a command connection that may never
        // come. Without this the session stayed "active" forever, which blocked
        // pairing and every new transfer ("another transfer is already running").
        if (line.includes('[tcp] connection from') && session.finishTimer) {
          clearTimeout(session.finishTimer);
          session.finishTimer = null;
        }
        if (session.transferFinished && line.includes('[tcp] waiting for the next command connection')) {
          if (session.finishTimer) clearTimeout(session.finishTimer);
          const rebooting = session.rebootRequested;
          session.finishTimer = setTimeout(() => {
            if (active !== session || session.completed) return;
            session.completed = true;
            send('done', { message: rebooting
              ? 'Saves sent. The PS5 did not reconnect after restarting. Check the save on the PS5.'
              : 'Saves sent. The PS5 closed Data Transfer, so the transfer is finished.' });
            stopActive();
          }, rebooting ? UPLOAD_REBOOT_WAIT_MS : UPLOAD_CLOSE_WAIT_MS);
        }
        if (line.includes('[dt] power-button simulation signalled')) session.powerSignalled = true;
        if (line.includes('[data] connection from')) session.dataConnected = true;
        if (!session.transferFinished && !session.rebootRequested
            && (line.includes('[cmd] session ended:') || line.includes('[data] session ended:'))) {
          // The PS5 accepted the power button step, then closed before asking
          // for anything: on its screen, "Can't transfer data." (NW-102264).
          if (session.powerSignalled && !session.dataConnected && line.includes('[cmd] session ended: connection closed after 0/24 bytes')) {
            finish(new Error(UPLOAD_CLOSED_AFTER_POWER), session);
            return;
          }
          // GarlicTransfer Enhanced 0.5.0: the key oracle (GarlicSaves) gave
          // up, not the PS5: say so instead of blaming the console.
          const oracle = /key oracle closed the connection without keys \(\d+\/40 bytes\)/.exec(line);
          if (oracle) {
            finish(new Error(oracle[0]), session);
            return;
          }
          finish(new Error('The console closed the connection before any save data was sent. Please retry Data Transfer.'), session);
          return;
        }
      }
    });
    child.stderr.on('data', (data) => {
      const text = String(data).trim();
      if (active === session && text) send('log', { message: text });
    });
    child.on('error', (error) => finish(error, session));
    child.on('close', (code) => {
      session.processClosed = true;
      session.watch.stop();
      releaseUploadSession(session);
      if (active !== session) return;
      if (active === session && session.transferFinished && !session.completed && code === 0) {
        session.completed = true;
        send('done', { message: 'Save upload completed. The console closed the transfer session.' });
      }
      if (active === session && !session.completed && code !== 0) {
        finish(new Error(`source emulator exited with status ${code}`), session);
      } else {
        finish(undefined, session);
      }
    });
  })().catch((error) => finish(error, session)).finally(() => {
    session.preparing = false;
    releaseUploadSession(session);
  });
}

// Function = Oracle Reason
// GarlicTransfer Enhanced 0.5.0: "key oracle closed the connection without
// keys" only says the relay gave up; name why (queue closed, timeout).
function oracleReason(message) {
  const reason = oracleRelay?.lastError;
  if (!reason || !/key oracle closed the connection without keys/.test(message)) return message;
  return `${/^GarlicSaves\b/.test(reason) ? '' : 'GarlicSaves: '}${reason} (${message})`;
}

function finish(error, session = active) {
  if (active !== session) return;
  const current = active;
  const message = error ? oracleReason(error.message) : '';
  stopActive();
  if (pendingRememberPairing !== null) applyRememberPairing(pendingRememberPairing);
  if (error) send('error', { message });
  else if (current && !current.completed) send('status', { message: 'Transfer stopped.' });
}

function resolvedInterfaceLanguage(preference) {
  return i18n.resolve(preference, app.getPreferredSystemLanguages());
}

async function loadInterface(language, page) {
  const previous = interfaceLanguage;
  interfaceLanguage = language;
  i18n.setLanguage(language);
  const query = { ...(page ? { language, page } : { language }), youtubeMode: loadSettings().youtubeMode === true ? '1' : '0' };
  try {
    await window.loadFile(path.join(__dirname, 'index.html'), { query });
  } catch (error) {
    interfaceLanguage = previous;
    i18n.setLanguage(previous);
    throw error;
  }
}

app.whenReady().then(() => {
  let startup;
  try {
    sessionLog = openSessionLog(path.join(app.getPath('userData'), 'logs'), { version: app.getVersion() });
  } catch (error) {
    console.warn('Could not open the session log:', error.message);
  }
  try {
    registerSkinHandler(protocol, url => resolveSkinAsset(path.join(__dirname, 'skins'), skinsFolder(), url));
    // GarlicTransfer Enhanced: size and position from the last launch.
    const windowStateFile = path.join(app.getPath('userData'), 'window-state.json');
    let workAreas = [];
    try { workAreas = screen.getAllDisplays().map(display => display.workArea); } catch { workAreas = []; }
    const windowState = readWindowState(windowStateFile, workAreas);
    window = new BrowserWindow({
      show: false,
      width: windowState.width,
      height: windowState.height,
      ...(windowState.x !== undefined ? { x: windowState.x, y: windowState.y } : {}),
      minWidth: 1000,
      minHeight: 680,
      autoHideMenuBar: process.platform !== 'darwin',
      backgroundColor: '#11151b',
      icon: path.join(__dirname, 'icon.png'),
      webPreferences: {
        backgroundThrottling: false,
        preload: path.join(__dirname, 'preload.cjs'),
        contextIsolation: true,
        nodeIntegration: false,
        sandbox: true,
      },
    });
    if (windowState.maximized) window.once('show', () => window.maximize());
    windowTracker = trackWindow(window, windowStateFile, { zoom: windowState.zoom });
    window.webContents.on('render-process-gone', (_event, details) => {
      sessionLog?.write('crash', { message: `The interface stopped (${details?.reason || 'unknown'}, exit code ${details?.exitCode ?? '?'}).` });
    });
    startup = createStartup(window, {
      ipcMain, pageUrl: pathToFileURL(path.join(__dirname, 'index.html')).href,
      onWarning: message => {
        console.warn(`[startup] ${message}`);
        send('log', { message: `[startup] ${message}` });
      },
    });
    if (upstreamImport) {
      window.webContents.once('did-finish-load', () => {
        if (upstreamImport.error) {
          send('log', { message: `[enhanced] Could not import GarlicTransfer settings: ${upstreamImport.error}` });
          return;
        }
        const parts = ['settings', upstreamImport.accounts && 'saved account names',
          upstreamImport.pairings && `${upstreamImport.pairings} PS5 pairing(s)`].filter(Boolean);
        send('log', { message: `[enhanced] Imported ${parts.join(', ')} from GarlicTransfer. Authorize this installation in Settings to use GarlicSaves workers.` });
      });
    }
    // GarlicTransfer Enhanced: on Linux the system python3 runs the backend;
    // say at once if it or one of its modules is missing.
    if (process.platform === 'linux') {
      window.webContents.once('did-finish-load', () => setTimeout(() => {
        const problem = checkLinuxPython({ python: pythonBin() });
        if (!problem) return;
        const what = problem.missing.includes('python') ? 'python3' : problem.missing.join(', ');
        send('log', { message: `[python] Missing on this PC: ${what}. Install with: ${problem.command}` });
        void dialog.showMessageBox(window, {
          type: 'warning',
          title: PROJECT.displayName,
          message: i18n.t('Python is not ready for transfers'),
          detail: `${i18n.t('Missing on this PC:')} ${what}\n\n${i18n.t('Install it with this command in a terminal, then restart the app:')}\n${problem.command}`,
        });
      }, 1000));
    }
    // Temporary folders left by earlier runs (crash, forced close, failed
    // transfer) are removed once the window is up.
    window.webContents.once('did-finish-load', () => setTimeout(() => {
      const { removed, bytes } = tempSession.sweep();
      if (removed) send('log', { message: `[storage] Removed ${formatMegabytes(bytes)} MB of temporary files left by an earlier session.` });
    }, 3000));
    registerAccountClose({ app, window, ipcMain, dialog,
      beforeClose: closeLocalServices,
      onError: error => send('log', { message: `Account close: ${error.message}` }) });
    let language = 'en';
    try { language = resolvedInterfaceLanguage(loadSettings().uiLanguage); }
    catch (error) { console.warn('Could not read startup preferences:', error.message); }
    return loadInterface(language).catch(error => {
      startup.fail(`The interface could not start: ${error.message}`);
      dialog.showErrorBox(`${PROJECT.displayName} could not load`, String(error.message || error));
    });
  } catch (error) {
    if (startup) startup.fail(`The interface could not start: ${error.message}`);
    else {
      console.error(`Could not start ${PROJECT.displayName}:`, error);
      dialog.showErrorBox(`${PROJECT.displayName} could not start`, String(error.message || error));
      app.quit();
    }
  }
});

app.on('will-quit', stopActive);
app.on('will-quit', () => sessionLog?.close());
// Errors nobody caught are written to the session log; the monitor does not
// change what Electron does with them.
// Once per process (the tests load this file many times).
const watchCrashes = typeof process.on === 'function' && !process[Symbol.for('gte.crashWatch')];
if (watchCrashes) process[Symbol.for('gte.crashWatch')] = true;
if (watchCrashes) process.on('uncaughtExceptionMonitor', error => sessionLog?.write('crash', { message: `Uncaught error: ${error?.stack || error}` }));
if (watchCrashes) process.on('unhandledRejection', reason => {
  console.warn('Unhandled rejection:', reason);
  sessionLog?.write('crash', { message: `Unhandled rejection: ${reason?.stack || reason}` });
});
app.on('will-quit', () => {
  if (!pairingSessionDirectory) return;
  try {
    fs.rmSync(pairingSessionDirectory, { recursive: true, force: true });
  } catch (error) {
    console.warn('Could not remove session pairing files:', error.message);
  }
});
app.on('will-quit', () => localHelper.stop());
// After the backends have been stopped: this run's temporary folder goes.
app.on('quit', () => { tempSession.close(); });
app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit();
});

ipcMain.handle('dialog:output', async () => {
  const result = await dialog.showOpenDialog(window, { properties: ['openDirectory', 'createDirectory'] });
  return result.canceled ? null : result.filePaths[0];
});

ipcMain.handle('dialog:metadata', async () => {
  const result = await dialog.showOpenDialog(window, {
    properties: ['openFile'],
    filters: [{ name: i18n.t('SQLite metadata'), extensions: ['db'] }, { name: i18n.t('All files'), extensions: ['*'] }],
  });
  return result.canceled ? null : result.filePaths[0];
});

ipcMain.handle('dialog:assets', async () => {
  const result = await dialog.showOpenDialog(window, { properties: ['openDirectory'] });
  return result.canceled ? null : result.filePaths[0];
});

ipcMain.handle('dialog:external-folder', async () => {
  const result = await dialog.showOpenDialog(window, { properties: ['openDirectory'] });
  return result.canceled ? null : result.filePaths[0];
});

// Function = External Save Info
// Names and sizes of the external save files (one file, or the files of a
// folder), so the Upload page shows them instead of "0.0 MiB".
ipcMain.handle('upload:external-info', async (_event, { image } = {}) => {
  if (typeof image !== 'string' || !image.trim()) return null;
  const target = path.resolve(image);
  const stat = await fs.promises.stat(target).catch(() => null);
  if (!stat) return null;
  const items = stat.isDirectory()
    ? (await fs.promises.readdir(target, { withFileTypes: true })).filter(item => item.isFile()).slice(0, 500)
      .map(item => ({ name: item.name, full: path.join(target, item.name) }))
    : [{ name: path.basename(target), full: target }];
  const files = [];
  for (const item of items) {
    const info = await fs.promises.stat(item.full).catch(() => null);
    if (info?.isFile()) files.push({ file: item.name, size: info.size, modifiedAt: info.mtimeMs });
  }
  files.sort((a, b) => a.file.localeCompare(b.file));
  return { bytes: files.reduce((sum, file) => sum + file.size, 0), files };
});

ipcMain.handle('dialog:external-save', async (_event, { output } = {}) => {
  // GarlicTransfer Enhanced 0.5.5: for an upload (a saves folder is given),
  // the save and its .bin key can be chosen together, and the key next to a
  // chosen save is added anyway. Replacing one file of a save stays one file.
  const upload = typeof output === 'string' && output.trim() !== '';
  const result = await dialog.showOpenDialog(window, {
    properties: upload ? ['openFile', 'multiSelections'] : ['openFile'],
    filters: [{ name: i18n.t('All files'), extensions: ['*'] }],
  });
  if (result.canceled || !result.filePaths.length) return null;
  return upload ? stagePairedExternal(result.filePaths, output) : result.filePaths[0];
});

// Function = Stage Paired External
// One file stays where it is; a save with its key is copied to one folder.
function stagePairedExternal(selected, output) {
  const files = externalFiles.pairedFiles(selected);
  if (files.length > 1 && (typeof output !== 'string' || !output.trim())) throw new Error('Choose a saves folder in Settings first.');
  return externalFiles.stageExternalFiles(files, files.length > 1 ? otherDataPath(output, `external-files-${Date.now()}`) : '');
}

function runExportZip(args) {
  return new Promise((resolve, reject) => {
    const child = spawn(pythonBin(), ['-m', 'poc.dt_export_zip', ...args], {
      cwd: workDir,
      env: { ...childEnv(), PYTHONPATH: resourceRoot },
    });
    let output = '';
    child.stdout.on('data', (data) => { output += data; });
    child.stderr.on('data', (data) => { output += data; });
    child.on('error', reject);
    child.on('close', (code) => {
      if (code !== 0) return reject(new Error(output.trim() || 'zip operation failed'));
      try {
        resolve(JSON.parse(output.trim().split('\n').pop()));
      } catch (error) {
        reject(error);
      }
    });
  });
}

ipcMain.handle('dialog:export-zip', async (_event, { output, entryId, suggestedName, storage = false }) => {
  const result = await dialog.showSaveDialog(window, {
    defaultPath: suggestedName || `save-entry-${entryId}.zip`,
    filters: [{ name: i18n.t('ZIP archive'), extensions: ['zip'] }],
  });
  if (result.canceled || !result.filePath) return null;
  if (storage) return withStorage(paths => runStorageCommand('export', paths.libraryRoot,
    '--entry', String(entryId), '--out', result.filePath), entryId, output);
  return runExportZip(['export', '--library', output, '--entry-id', String(entryId), '--out', result.filePath]);
});

// Function = Choose ZIP
async function chooseSaveZip() {
  const result = await dialog.showOpenDialog(window, {
    properties: ['openFile'],
    filters: [{ name: i18n.t('ZIP archive'), extensions: ['zip'] }],
  });
  return result.canceled ? null : result.filePaths[0] || null;
}

ipcMain.handle('save-editor:choose-zip', chooseSaveZip);
ipcMain.handle('dialog:external-zip', async (_event, { output }) => {
  const archive = await chooseSaveZip();
  if (!archive) return null;
  const workspace = otherDataPath(output, `external-zip-${Date.now()}`);
  const { title_id: titleId } = await runExportZip(['extract', '--archive', archive, '--out', workspace]);
  return { folder: workspace, titleId };
});

// GarlicTransfer Enhanced: a save file, save folder or save ZIP dropped on
// the Upload page. Same checks as the three Add buttons, without a dialog.
ipcMain.handle('upload:dropped-item', async (_event, { droppedPath, output } = {}) => {
  const item = classifyDroppedItem(droppedPath);
  if (item.kind === 'save') return { kind: 'save', path: stagePairedExternal([item.path], output) };
  if (item.kind !== 'zip') return item;
  if (typeof output !== 'string' || !output.trim()) throw new Error('Choose a saves folder in Settings first.');
  const workspace = otherDataPath(output, `external-zip-${Date.now()}`);
  const { title_id: titleId } = await runExportZip(['extract', '--archive', item.path, '--out', workspace]);
  return { kind: 'zip', folder: workspace, titleId };
});

ipcMain.handle('transfer:download', (_event, options) => startDownload(options));
ipcMain.handle('transfer:open-download-folder', (_event, { output, entryId } = {}) => {
  if (typeof output !== 'string' || !output.trim() || !String(entryId ?? '').trim()
      || !Number.isSafeInteger(Number(entryId)) || Number(entryId) < 0) {
    throw new Error('Select a downloaded save to open its location.');
  }
  const root = path.resolve(workDir, output);
  let selected, failure;
  try {
    const entry = readManifestEntry(root, entryId);
    for (const item of entry.files) {
      try { selected = localSaveFile(root, entryId, item?.file); break; }
      catch (error) { failure = error; }
    }
  } catch (error) { failure = error; }
  if (selected) {
    shell.showItemInFolder(selected);
    return selected;
  }
  // GarlicTransfer Enhanced: not a complete save, but its folder exists.
  const folder = consoleSaveFolder(root, entryId);
  if (!folder) throw failure || new Error('The downloaded save files no longer exist.');
  void shell.openPath(folder);
  return folder;
});
ipcMain.handle('transfer:pair', (_event, options) => startPairing(options));
ipcMain.handle('transfer:pair-status', (_event, identity) => {
  if (!identity?.hostId || !identity?.systemVersion) return false;
  return Boolean(existingPairingPrefix(pairingSessionRoot(), identity));
});
ipcMain.handle('transfer:pair-info', (_event, identity) => pairingInfo(pairingSessionRoot(), identity));
ipcMain.handle('transfer:pair-infos', (_event, identities) => pairingInfos(pairingSessionRoot(), identities));
// Function = Forget Console Pairing
ipcMain.handle('transfer:forget-pairing', (_event, identity) => {
  requireTransferAvailable();
  const roots = new Set([app.getPath('userData'), pairingSessionDirectory].filter(Boolean));
  let removed = 0;
  for (const root of roots) removed += forgetPairings(root, identity);
  return { status: 'unpaired', removed };
});
ipcMain.handle('transfer:select', (_event, entryIds) => {
  if (!active || active.kind !== 'download' || !active.awaitingSelection || !active.process) {
    throw new Error('no download session is waiting for a selection');
  }
  if (!Array.isArray(entryIds) || !entryIds.length) throw new Error('select at least one save');
  active.awaitingSelection = false;
  active.process.stdin.write(`${JSON.stringify({ entryIds })}\n`);
});
ipcMain.handle('transfer:finish', () => {
  if (!active || active.kind !== 'download' || !active.awaitingSelection || !active.process) {
    throw new Error('no download session is ready to finish');
  }
  active.awaitingSelection = false;
  active.process.stdin.write(`${JSON.stringify({ action: 'finish' })}\n`);
});
ipcMain.handle('transfer:upload', (_event, options) => startUpload(options));
ipcMain.handle('transfer:users', (_event, metadataPath) => getUsers(metadataPath));
ipcMain.handle('transfer:inventory', (_event, metadataPath) => getInventory(metadataPath));
ipcMain.handle('local:inventory', (_event, assets) => runLocalSaveOperation('list', [assets]));
ipcMain.handle('local:profiles', (_event, assets) => runLocalSaveOperation('profiles', [assets]));

// Function = Storage State
ipcMain.handle('storage:state', () => withStorage(async paths => ({ ...await pcStore.status(), ...paths, active: true })));
ipcMain.handle('storage:inventory', storageInventory);

ipcMain.handle('local:export', async (_event, { assets, entryId, filename, localSource, storageRoot }) => {
  if (active) throw new Error('stop the active transfer before exporting a local save');
  const result = await dialog.showOpenDialog(window, { properties: ['openDirectory', 'createDirectory'] });
  if (result.canceled) return null;
  if (active) throw new Error('stop the active transfer before exporting a local save');
  if (localSource === 'localfolder') return withStorage(() => localFolder.export(entryId, filename, result.filePaths[0]), entryId, storageRoot);
  if (localSource === 'pc') return withStorage(() => pcStore.export(entryId, filename, result.filePaths[0]), entryId, storageRoot);
  return runLocalSaveOperation('export', [assets, String(entryId), filename, result.filePaths[0]]);
});
ipcMain.handle('local:import', (_event, { assets, entryId, filename, source, localSource, storageRoot }) => {
  if (active) throw new Error('stop the active transfer before replacing a local save');
  if (localSource === 'localfolder') return withStorage(() => localFolder.replace(entryId, filename, source), entryId, storageRoot);
  if (localSource === 'pc') return withStorage(() => pcStore.replace(entryId, filename, source), entryId, storageRoot);
  return runLocalSaveOperation('import', [assets, String(entryId), filename, source]);
});
ipcMain.handle('app:version', () => app.getVersion());
// GarlicTransfer Enhanced: the last update found, so the renderer never
// chooses what gets downloaded and installed (auto_update.cjs).
let lastUpdate = null, updateInstalling = false;
const updateInstallKind = () => autoUpdate.installKind({ packaged: app.isPackaged });
// Function = Megabytes
function formatMegabytes(bytes) {
  return (Math.round((bytes / 1048576) * 10) / 10).toLocaleString('en-US');
}

// GarlicTransfer Enhanced: Settings → Storage (temporary files).
ipcMain.handle('storage:temp-usage', () => tempSession.usage());
ipcMain.handle('storage:temp-clean', () => {
  if (active || hasActiveSaveJob() || storageOperations) throw new Error('Finish the current transfer or save operation first.');
  return tempSession.sweep();
});

ipcMain.handle('updates:check', async () => {
  const result = await checkForUpdates(app.getVersion(), {
    proxyUrl: loadSettings().proxyUrl,
    // electron-builder sets this variable only inside the portable Windows exe.
    portable: Boolean(process.env.PORTABLE_EXECUTABLE_FILE),
  });
  const kind = updateInstallKind();
  lastUpdate = result;
  return { ...result, installKind: kind, autoInstall: autoUpdate.canInstall(result, kind) };
});
// Function = Install Update
ipcMain.handle('updates:install', async (event) => {
  const update = lastUpdate, kind = updateInstallKind();
  if (!autoUpdate.canInstall(update, kind)) throw new Error('This copy cannot install updates by itself. Download the update from the release page.');
  if (active || hasActiveSaveJob() || storageOperations) throw new Error('Finish the current transfer or save operation first.');
  if (updateInstalling) throw new Error('The update is already being installed.');
  updateInstalling = true;
  const progress = detail => { if (!event.sender.isDestroyed()) event.sender.send('updates:progress', detail); };
  try {
    const proxyUrl = loadSettings().proxyUrl;
    const file = await autoUpdate.downloadUpdate(update, {
      fetchImpl: (url, options) => fetchRemote(url, options, proxyUrl),
      directory: tempSession.update,
      onProgress: ({ received, total }) => progress({ phase: 'download', received, total }),
    });
    if (active || hasActiveSaveJob() || storageOperations) throw new Error('Finish the current transfer or save operation first.');
    progress({ phase: 'install' });
    autoUpdate.installUpdate(file, kind);
    // Let the renderer show "Restarting…", then close so the update can replace this copy.
    setTimeout(() => app.quit(), 800);
    return { installing: true };
  } catch (error) {
    updateInstalling = false;
    throw error;
  }
});
ipcMain.handle('updates:open', (_event, downloadUrl) => {
  if (!isUpdateUrl(downloadUrl)) {
    throw new Error('Invalid update download URL');
  }
  return shell.openExternal(downloadUrl);
});
// Function = Enhanced About and Support
ipcMain.handle('enhanced:about', () => aboutInfo(app.getVersion()));
// "The PS5 is not found" (enhanced/network_check.cjs): read-only checks, and
// on Windows one repair with an administrator approval.
let lastNetworkCheck = null;
ipcMain.handle('enhanced:network-check', async (_event, ps5) => {
  const host = typeof ps5 === 'string' && net.isIPv4(ps5.trim()) ? ps5.trim() : '';
  const results = networkCheck.cardChecks(networkCheck.cards(), { ps5: host });
  if (host) {
    const port = String(Number(loadSettings().discoveryPort) || 1006);
    const [pinged, answered] = await Promise.all([
      networkCheck.ping(host),
      runDiscovery(['-m', 'poc.dt_discovery', '--routes', JSON.stringify([{ bind: '', target: host }]), '--port', port])
        .then(found => withoutEmulatedConsoles(found).length > 0).catch(() => false),
    ]);
    results.push(...networkCheck.reachChecks({ ps5: host, pinged, answered }));
  }
  try {
    if (process.platform === 'win32') {
      results.push(...networkCheck.windowsChecks(JSON.parse(await runPowerShell(networkCheck.WINDOWS_READ, 30000))));
    } else if (process.platform === 'darwin') {
      const globalState = await new Promise(resolve => childProcess.execFile('/usr/libexec/ApplicationFirewall/socketfilterfw',
        ['--getglobalstate'], { timeout: 5000 }, (_error, stdout) => resolve(String(stdout || ''))));
      results.push(...networkCheck.macChecks({ globalState }));
    } else {
      const [ufw, firewalld] = await Promise.all([networkCheck.serviceActive('ufw'), networkCheck.serviceActive('firewalld')]);
      results.push(...networkCheck.linuxChecks({ ufw, firewalld }));
    }
  } catch (error) {
    results.push({ id: 'system', state: 'info', title: 'The firewall could not be read', detail: String(error.message || error) });
  }
  // 0.5.5 (A3): ports free, link-local IPv6, then the five steps.
  const settings = loadSettings();
  const ports = [[Number(settings.sourcePort) || 1004, 'tcp'], [Number(settings.dataPort) || 1005, 'tcp'], [Number(settings.discoveryPort) || 1006, 'udp']];
  const running = Boolean(active);
  const states = running ? [] : await Promise.all(ports.map(([port, protocol]) => networkCheck.portState(port, protocol)));
  results.push(...networkCheck.portChecks(ports.map(([port, protocol], index) => ({ port, protocol, state: states[index] })), { transferRunning: running }));
  results.push(...networkCheck.ipv6Checks(require('node:os').networkInterfaces()));
  sessionLog?.write('log', { message: `[network-check] ${results.map(item => `${item.state}:${item.id}`).join(' ')}` });
  // 0.5.1: the last result goes into a bug report (titles only, no address).
  lastNetworkCheck = results.map(item => ({ state: item.state, title: item.title }));
  return { platform: process.platform, results, steps: networkCheck.steps(results) };
});
// 0.5.5 (A3): the system page that fixes a step (VPN, firewall).
ipcMain.handle('enhanced:open-network-settings', async (_event, kind) => {
  const pages = {
    win32: { 'vpn-settings': 'ms-settings:network-vpn', 'firewall-settings': 'ms-settings:windowsdefender' },
    darwin: { 'vpn-settings': 'x-apple.systempreferences:com.apple.NetworkExtensionSettingsUI', 'firewall-settings': 'x-apple.systempreferences:com.apple.preference.security?Firewall' },
  }[process.platform] || {};
  const page = pages[kind];
  if (!page) return false;
  await shell.openExternal(page);
  return true;
});
ipcMain.handle('enhanced:network-repair', async () => {
  if (process.platform !== 'win32') throw new Error('Repair is available on Windows. Follow the steps for your system.');
  const settings = loadSettings();
  await elevate(networkCheck.windowsRepairScript(settings));
  send('log', { message: '[network] Network repaired: Private network, firewall rule for the PS5, old or blocking rules removed.' });
  return true;
});
// Session logs (enhanced/session_log.cjs): the folder, and whether the
// previous launch ended without closing normally.
// N5: the Android app's "Back up everything" ZIP into the PC Library.
ipcMain.handle('enhanced:import-android-backup', async (_event, request = {}) => {
  const root = String(request.root || '');
  if (!root) throw new Error('Choose the saves folder first.');
  const picked = await dialog.showOpenDialog(window, {
    properties: ['openFile'], filters: [{ name: 'ZIP', extensions: ['zip'] }],
  });
  if (picked.canceled || !picked.filePaths[0]) return null;
  return new Promise((resolve, reject) => {
    const child = spawn(pythonBin(), ['-m', 'poc.dt_android_import', picked.filePaths[0], root],
      { cwd: workDir, env: { ...childEnv(), PYTHONPATH: resourceRoot } });
    let output = '';
    child.stdout.on('data', data => { output += data; });
    child.stderr.on('data', data => { output += data; });
    child.on('error', reject);
    child.on('close', () => {
      let result;
      try { result = JSON.parse(output.trim().split('\n').pop()); } catch { result = { error: output.trim() || 'the import stopped' }; }
      if (result.error) reject(new Error(result.error));
      else resolve(result);
    });
  });
});

// N2: copies kept before the daily automatic backup replaces Library saves.
ipcMain.handle('enhanced:auto-backup-snapshot', async (_event, request = {}) => {
  const result = await require('./enhanced/auto_backup_store.cjs').snapshot({
    root: String(request.root || ''), hostId: String(request.hostId || ''), users: Array.isArray(request.users) ? request.users : [],
  });
  return result ? { folder: result.folder, users: result.users } : null;
});

ipcMain.handle('enhanced:logs-folder', async () => {
  if (!sessionLog) return false;
  return (await shell.openPath(sessionLog.dir)) === '';
});
ipcMain.handle('enhanced:previous-session', () => (sessionLog?.previous
  ? { name: sessionLog.previous.name, crashed: sessionLog.previous.crashed } : null));
// Interface size: 0.9, 1, 1.1 or 1.25 (enhanced/window_state.cjs).
ipcMain.handle('enhanced:zoom', (_event, value) => (windowTracker
  ? (value === undefined ? windowTracker.zoom() : windowTracker.setZoom(value)) : 1));
ipcMain.handle('enhanced:support-links', () => publicSupportLinks());
// Function = Official Library Offer
function libraryMigrationContext() {
  return { legacyRoot: legacyDownloads, currentRoot: configuredStorageRoot(), userData: app.getPath('userData') };
}
function requireIdleStorage() {
  if (active || hasActiveSaveJob() || storageOperations) throw new Error('Finish the current transfer or save operation first.');
}
ipcMain.handle('enhanced:library-migration', () => migrationStatus(libraryMigrationContext()));
ipcMain.handle('enhanced:library-migration-copy', async () => {
  requireIdleStorage();
  storageOperations++;
  try {
    return await copyLibrary({ ...libraryMigrationContext(),
      onProgress: ({ copied }) => send('log', { message: `[library] Copied ${copied} files from GarlicTransfer…` }) });
  } finally {
    storageOperations--;
  }
});
ipcMain.handle('enhanced:library-migration-use-legacy', () => {
  requireIdleStorage();
  if (!legacyDownloads) throw new Error('No GarlicTransfer library to use.');
  saveSettings({ ...loadSettings(), output: legacyDownloads, assets: legacyDownloads });
  rememberDecision(app.getPath('userData'), 'use-legacy');
  return { output: legacyDownloads };
});
ipcMain.handle('enhanced:library-migration-dismiss', () => {
  rememberDecision(app.getPath('userData'), 'dismissed');
  return true;
});
ipcMain.handle('enhanced:forget-pairings', () => {
  if (active) throw new Error('Finish the current transfer first.');
  const forgotten = forgetSavedPairings(app.getPath('userData'));
  if (pairingSessionDirectory) forgetSavedPairings(pairingSessionDirectory);
  return { forgotten };
});
// GarlicTransfer Enhanced: links inside release notes. Only https links to
// the project's own sites open.
const NOTE_HOSTS = new Set(['github.com', 'ko-fi.com', 'garlicsaves.com', 'www.garlicsaves.com']);
ipcMain.handle('enhanced:open-link', (_event, url) => {
  let parsed;
  try { parsed = new URL(String(url)); } catch { throw new Error('Unknown link'); }
  if (parsed.protocol !== 'https:' || !NOTE_HOSTS.has(parsed.hostname)) throw new Error('Unknown link');
  return shell.openExternal(parsed.href);
});
// GarlicTransfer Enhanced: before an upload reads the user list from the PS5
// (which needs a console restart), check that the saves folder is the right one.
ipcMain.handle('enhanced:saves-folder-check', (event, request = {}) => {
  const documents = app.getPath('documents');
  return checkSavesFolder({
    root: typeof request.root === 'string' ? request.root : '',
    hostId: typeof request.hostId === 'string' ? request.hostId : '',
    places: [path.join(documents, 'GarlicTransferEnhanced'), path.join(documents, 'GarlicTransfer'),
      // X:\GarlicTransferEnhanced and X:\GarlicTransfer on every Windows drive.
      ...(process.platform === 'win32' ? 'CDEFGHIJKLMNOPQRSTUVWXYZ'.split('')
        .flatMap(drive => [`${drive}:\\GarlicTransferEnhanced`, `${drive}:\\GarlicTransfer`]) : [])],
  });
});
// GarlicTransfer Enhanced: transfer history and bug report (Help page).
ipcMain.handle('enhanced:history', () => transferHistory.list());
ipcMain.handle('enhanced:history-clear', () => {
  transferHistory.clear();
  return [];
});
// GarlicTransfer Enhanced: GarlicSaves queue and workers online (sidebar).
const garlicStatus = createStatusReader({
  fetchImpl: (url, options) => fetchRemote(url, options, loadSettings().proxyUrl),
  serverUrl: () => loadSettings().serverUrl,
});
// GarlicTransfer Enhanced 0.5.1: Settings → Oracle → "Set up a jailbroken PS5"
// sends the helper and checks its key and save services.
ipcMain.handle('enhanced:local-oracle-test', async (event, host) => {
  if (!window || event.sender !== window.webContents) throw new Error('Not allowed.');
  if (active || hasActiveSaveJob() || storageOperations) throw new Error('Finish the current transfer or save operation first.');
  const result = await checkLocalOracle(host, {
    ensureTransfer: (target, port) => localHelper.ensureTransfer(target, port),
    ensureSave: target => localHelper.ensure(target),
  });
  send('log', { message: `[local] Jailbroken PS5 test: ${result.steps.map(step => `${step.id} ${step.state}`).join(', ')}` });
  return result;
});
// GarlicTransfer Enhanced 0.5.1: is the free queue suspended (enhanced/free_queue.cjs)?
const freeQueueGate = freeQueue.createFreeQueueGate({
  readStats: () => garlicStatus.read(),
  readPriority: () => priorityAccount.read(),
});
ipcMain.handle('enhanced:garlic-status', async (_event, { force = false } = {}) => {
  if (force === true) return garlicStatusWatch.refresh();
  try { return await garlicStatus.read(); }
  catch (error) { return { error: error.name === 'AbortError' ? 'GarlicSaves did not answer in time.' : error.message }; }
});
// Every 5 seconds while the window asks for it, also in the background.
const garlicStatusWatch = createStatusWatch({
  reader: garlicStatus,
  hidden: () => !window || window.isDestroyed() || window.isMinimized() || !window.isVisible(),
  send: update => { if (window && !window.isDestroyed()) window.webContents.send('enhanced:garlic-status-update', update); },
});
ipcMain.handle('enhanced:garlic-status-watch', (_event, { on = false } = {}) => garlicStatusWatch.watch(on === true));

// GarlicTransfer Enhanced: settings export and import (Settings page).
ipcMain.handle('enhanced:settings-export', async (event, { preferences = {} } = {}) => {
  const stamp = new Date().toISOString().slice(0, 10);
  const result = await dialog.showSaveDialog(BrowserWindow.fromWebContents(event.sender) || window, {
    defaultPath: path.join(app.getPath('documents'), `GarlicTransferEnhanced-settings-${stamp}.json`),
    filters: [{ name: i18n.t('Settings file'), extensions: ['json'] }],
  });
  if (result.canceled || !result.filePath) return null;
  const { accounts } = await accountStore.getState();
  const backup = buildBackup({ settings: loadSettings(), accounts, preferences, appVersion: app.getVersion() });
  fs.writeFileSync(result.filePath, `${JSON.stringify(backup, null, 2)}\n`, { mode: 0o600 });
  return { file: result.filePath, accounts: backup.accounts.length };
});
ipcMain.handle('enhanced:settings-import', async (event) => {
  if (active || hasActiveSaveJob() || storageOperations) throw new Error('Finish the current transfer or save operation first.');
  const result = await dialog.showOpenDialog(BrowserWindow.fromWebContents(event.sender) || window, {
    properties: ['openFile'],
    filters: [{ name: i18n.t('Settings file'), extensions: ['json'] }],
  });
  if (result.canceled || !result.filePaths[0]) return null;
  const backup = readBackup(fs.readFileSync(result.filePaths[0], 'utf8'));
  const previous = loadSettings();
  saveSettings({ ...previous, ...backup.settings });
  if (typeof backup.settings.rememberPairing === 'boolean') applyRememberPairing(backup.settings.rememberPairing);
  let accounts = 0;
  for (const account of backup.accounts) {
    try { await accountStore.add(account.id, account.name); accounts++; }
    catch { try { await accountStore.add(account.id, ''); accounts++; } catch { /* already saved */ } }
  }
  return { preferences: backup.preferences, accounts, skippedPaths: backup.skippedPaths,
    language: resolvedInterfaceLanguage(loadSettings().uiLanguage) !== interfaceLanguage };
});
ipcMain.handle('enhanced:reload-window', async (event) => {
  if (!window || window.isDestroyed() || event.sender !== window.webContents || active) return false;
  await loadInterface(resolvedInterfaceLanguage(loadSettings().uiLanguage), 'settings');
  return true;
});

// GarlicSaves status for a bug report: the last value, or a short wait.
async function bugReportGarlic() {
  try {
    return await Promise.race([garlicStatus.read(), new Promise(resolve => setTimeout(() => resolve(null), 2500))]);
  } catch (error) { return { error: error.message }; }
}
// 0.5.1: the Python the backend runs, for a bug report.
function bugReportPython() {
  return new Promise(resolve => {
    childProcess.execFile(pythonBin(), ['--version'], { timeout: 5000, windowsHide: true },
      (error, stdout, stderr) => resolve(error ? `not found (${error.code || error.message})` : String(stdout || stderr).trim()));
  });
}
function bugReportApp() {
  return { version: app.getVersion(), packaged: app.isPackaged, portable: Boolean(process.env.PORTABLE_EXECUTABLE_FILE),
    language: interfaceLanguage, systemLanguages: app.getPreferredSystemLanguages(),
    installKind: updateInstallKind(), chromeos: chromeOs.isChromeOs() };
}
// 0.5.5 (A10): Linux on a Chromebook, told on the Console page.
ipcMain.handle('enhanced:platform-info', () => ({ platform: process.platform, arch: process.arch, chromeos: chromeOs.isChromeOs() }));
// GarlicTransfer Enhanced 0.6.0: the Save Editor page (save-editors/).
const saveEditors = createSaveEditors({ python: pythonBin(), resourceRoot, userData: app.getPath('userData'), env: () => childEnv() });
registerSaveEditors({ ipcMain, dialog, shell, BrowserWindow, service: saveEditors });

ipcMain.handle('enhanced:bug-summary', (_event, problem) => summaryText({ app: bugReportApp(), problem }));
ipcMain.handle('enhanced:bug-report', async (event, log, problem) => {
  const stamp = new Date().toISOString().slice(0, 16).replace(/[:T]/g, '-');
  const result = await dialog.showSaveDialog(BrowserWindow.fromWebContents(event.sender) || window, {
    defaultPath: path.join(app.getPath('downloads'), `GarlicTransferEnhanced-bug-report-${stamp}.zip`),
    filters: [{ name: i18n.t('ZIP archive'), extensions: ['zip'] }],
  });
  if (result.canceled || !result.filePath) return null;
  const settings = loadSettings();
  const data = buildBugReport({
    app: bugReportApp(),
    settings,
    history: transferHistory.list(),
    log: typeof log === 'string' ? log.slice(-2_000_000) : '',
    previousLog: sessionLog?.previous ? readTail(sessionLog.previous.file) : '',
    saveEditorLog: saveEditors.readLog(),
    problem,
    garlic: settings.useRemoteOracle === false ? null : await bugReportGarlic(),
    python: await bugReportPython(),
    networkCheck: lastNetworkCheck,
  });
  fs.writeFileSync(result.filePath, data);
  shell.showItemInFolder(result.filePath);
  return { name: path.basename(result.filePath), bytes: data.length };
});
// The notes of the running version, shown once after an update.
ipcMain.handle('enhanced:whats-new', () => {
  const version = app.getVersion();
  const folders = [path.join(process.resourcesPath || '', 'release-notes'), path.join(__dirname, '..', '.github', 'release-notes')];
  for (const folder of folders) {
    try { return { version, notes: fs.readFileSync(path.join(folder, `v${version}.md`), 'utf8') }; } catch {}
  }
  return { version, notes: '' };
});
// Function = Priority Queue
// The GarlicSaves priority status of the authorized installation (Settings),
// and the GarlicSaves pages to get, renew, manage or cancel it, in a window
// of the app. The promise of priority-open ends when that window closes.
const priorityAccount = createAccountReader({
  fetchImpl: (url, options) => fetchRemote(url, options, loadSettings().proxyUrl),
  settings: () => loadSettings(),
});
const priorityWindow = createPriorityWindow({
  BrowserWindow, session, shell,
  parent: () => window,
  settings: () => {
    const settings = loadSettings();
    let proxyUrl = '';
    try { proxyUrl = normalizeProxyUrl(settings.proxyUrl); } catch { proxyUrl = ''; }
    return { serverUrl: settings.serverUrl, proxyUrl };
  },
});
ipcMain.handle('enhanced:priority-status', () => priorityAccount.read());
ipcMain.handle('enhanced:priority-open', (_event, kind) => {
  if (!['get', 'manage'].includes(kind)) throw new Error('Unknown GarlicSaves page.');
  return priorityWindow.open(kind);
});
ipcMain.handle('enhanced:open-support', (_event, id) => {
  const link = typeof id === 'string' ? supportLink(id) : null;
  if (!link) throw new Error('Unknown support link');
  return shell.openExternal(link.url);
});
// Function = Network Actions
function requireNetworkWindow(event) {
  if (!['win32', 'linux'].includes(process.platform)) throw new Error('Network settings are only available on Windows and Linux.');
  const frame = event.senderFrame;
  const appPage = pathToFileURL(path.join(__dirname, 'index.html')).href;
  if (!window || window.isDestroyed() || event.sender !== window.webContents ||
      !frame || frame !== event.sender.mainFrame || frame.url.split(/[?#]/, 1)[0] !== appPage) {
    throw new Error('Open network settings from the GarlicTransfer window.');
  }
}

ipcMain.handle('windows:firewall-helper', event => {
  requireNetworkWindow(event);
  return allowFirewallAccess();
});
ipcMain.handle('windows:network-status', (event, host) => {
  requireNetworkWindow(event);
  return getNetworkStatus(host);
});
// Function = Network Change
async function changeNetwork(event, action) {
  requireNetworkWindow(event);
  requireStableNetwork();
  if (active || hasActiveSaveJob()) throw new Error('Finish the active transfer or save operation before changing network settings.');
  networkChangePending = true;
  try {
    return await action();
  } finally {
    networkChangePending = false;
  }
}
ipcMain.handle('windows:adapter-properties', (event, host, interfaceIndex) =>
  changeNetwork(event, () => openAdapterProperties(host, interfaceIndex)));
ipcMain.handle('windows:set-network-profile', (event, host, interfaceIndex, profile) =>
  changeNetwork(event, () => setNetworkProfile(host, interfaceIndex, profile)));
ipcMain.handle('transfer:discover', (_event, options) => getConsoles(options));
ipcMain.handle('transfer:power', () => {
  if (active && active.kind === 'upload' && active.process && active.process.exitCode === null) {
    active.process.stdin.write('power\n');
  }
});
ipcMain.handle('transfer:cancel', () => {
  stopActive();
  transferWatch.end('stopped', 'Transfer stopped.');
});
ipcMain.handle('device:authorize', async (_event, options) => {
  if (deviceAuthorizationPending) throw new Error('Installation authorization is already in progress');
  const settings = loadSettings();
  const serverUrl = String(options?.serverUrl || settings.serverUrl);
  const proxyUrl = normalizeProxyUrl(options?.proxyUrl ?? settings.proxyUrl);
  deviceAuthorizationPending = true;
  try {
    const result = await authorizeDevice({
      serverUrl,
      proxyUrl,
      name: settings.uploadDisplayName || 'GarlicTransfer installation',
      onPending: detail => {
        if (window && !window.isDestroyed()) window.webContents.send('device:event', { type: 'pending', ...detail });
      },
      openExternal: uri => shell.openExternal(uri),
      onBrowserOpenFailed: (detail, error) => {
        if (window && !window.isDestroyed()) window.webContents.send('device:event', { type: 'browser-open-failed', ...detail });
        const code = String(error?.message || '').match(/0x[0-9a-f]+/i)?.[0];
        send('log', { message: `[authorization] Could not open the default browser${code ? ` (${code})` : ''}. Copy the authorization link into a browser to continue.` });
      },
    });
    saveSettings({ ...loadSettings(), serverUrl, proxyUrl, ...result });
    return { installationId: result.installationId, authorizedUser: result.authorizedUser };
  } finally {
    deviceAuthorizationPending = false;
  }
});
ipcMain.handle('settings:get', () => loadSettings());
// Function = Save Privacy Mode
ipcMain.handle('settings:youtube-mode', (_event, enabled) => {
  if (typeof enabled !== 'boolean') throw new TypeError('Choose whether Privacy mode is enabled.');
  saveSettings({ ...loadSettings(), youtubeMode: enabled });
  return enabled;
});
// Function = Save Worker Mode
ipcMain.handle('settings:worker-mode', (_event, enabled) => {
  if (typeof enabled !== 'boolean') throw new TypeError('Choose local or GarlicWorker mode.');
  saveSettings({ ...loadSettings(), useRemoteOracle: enabled });
  return enabled;
});
ipcMain.handle('settings:test-proxy', async (_event, options) => {
  try { return await testProxy(options); }
  catch (error) { return { error: error.message }; }
});
ipcMain.handle('settings:set', (_event, settings) => {
  const previous = loadSettings();
  const storageChanged = typeof settings?.output === 'string' && previous?.output
    && path.resolve(settings.output) !== path.resolve(previous.output);
  if (storageChanged && (active || hasActiveSaveJob() || storageOperations)) {
    throw new Error('Finish the current transfer or save operation before changing Save storage.');
  }
  const updated = { ...settings };
  if (typeof previous?.useRemoteOracle === 'boolean') updated.useRemoteOracle = previous.useRemoteOracle;
  if (typeof previous?.youtubeMode === 'boolean') updated.youtubeMode = previous.youtubeMode;
  saveSettings(updated);
  if (typeof settings?.rememberPairing === 'boolean') applyRememberPairing(settings.rememberPairing);
  return resolvedInterfaceLanguage(settings.uiLanguage) !== interfaceLanguage;
});
ipcMain.handle('settings:reload-language', async (event) => {
  if (!window || window.isDestroyed() || event.sender !== window.webContents
      || event.senderFrame !== window.webContents.mainFrame || active || confirmationPending) return false;
  const language = resolvedInterfaceLanguage(loadSettings().uiLanguage);
  if (language !== interfaceLanguage) await loadInterface(language, 'settings');
  return true;
});

// Function = Confirmation
ipcMain.handle('app:confirm', async (event, message) => {
  if (typeof message !== 'string' || !message.trim() || message.length > 4096) {
    throw new Error('Enter a confirmation message up to 4096 characters.');
  }
  const owner = window;
  if (!owner || owner.isDestroyed() || event?.sender !== owner.webContents
      || event.sender.isDestroyed?.() || confirmationPending) return false;
  confirmationPending = true;
  try {
    const result = await dialog.showMessageBox(owner, {
      type: 'question', title: PROJECT.displayName, message: message.trim(),
      buttons: [i18n.t('Cancel'), i18n.t('Continue')], defaultId: 0, cancelId: 0, noLink: true,
    });
    return window === owner && !owner.isDestroyed() && !event.sender.isDestroyed?.() && result.response === 1;
  } finally {
    confirmationPending = false;
  }
});

// Function = Account Actions
ipcMain.handle('accounts:get', () => accountStore.getState());
ipcMain.handle('accounts:add', (_event, id, name) => accountStore.add(id, name));
ipcMain.handle('accounts:rename', (_event, id, name) => accountStore.rename(id, name));
ipcMain.handle('accounts:remove', (_event, id) => accountStore.remove(id));
ipcMain.handle('accounts:select', (_event, id) => accountStore.select(id));
ipcMain.handle('accounts:display-mode', (_event, mode) => accountStore.setDisplayMode(mode));
ipcMain.handle('accounts:use-current', (_event, value) => accountStore.setUseCurrent(value));

// Privacy mode: system file windows open in the saves folder.
installPrivateDialogs(dialog, { enabled: () => loadSettings()?.youtubeMode === true, folder: () => defaultDownloads });

registerSaveEditor({
  temporaryRoot: tempSession.root,
  titleName,
  ipcMain,
  app,
  dialog,
  shell,
  python: pythonBin(),
  resourceRoot,
  workDir,
  pcStore,
  storageAccess: withStorage,
  localFolder,
  requireLocalFolderAvailable: requireTransferAvailable,
  requireStableNetwork,
  ensureLocalWorker: host => localHelper.ensure(host),
});

// Function = Skin Folder
function skinsFolder() { return externalSkinsFolder(app.isPackaged, app.getPath('exe'), app.getAppPath()); }
ipcMain.handle('skins:list', () => loadSkins(path.join(__dirname, 'skins'), skinsFolder()));
ipcMain.handle('skins:mascot', (_event, id) => getSkinMascot(path.join(__dirname, 'skins'), skinsFolder(), id));
ipcMain.handle('skins:theme', (_event, id) => getSkinTheme(path.join(__dirname, 'skins'), skinsFolder(), id));
ipcMain.handle('skins:open', async () => {
  const folder = skinsFolder(); fs.mkdirSync(folder, { recursive: true });
  const error = await shell.openPath(folder); if (error) throw new Error(error);
  return folder;
});
