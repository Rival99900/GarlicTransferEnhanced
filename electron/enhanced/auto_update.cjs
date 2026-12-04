// Downloads an update, checks it and installs it in place. Added by
// GarlicTransfer Enhanced.
//
// - Windows installer: runs the new setup silently; it closes this app,
//   updates the installed copy and starts it again.
// - Windows portable exe: a small script waits for this app to close,
//   replaces the portable exe and starts it again.
// - Linux AppImage: replaces the AppImage file and starts it again.
// - Other packages (macOS dmg, deb, source checkout): the release page opens,
//   as before.
//
// Every download is checked against GitHub's SHA-256 of the asset, or the
// SHA-512 in electron-builder's latest.yml. Without a checksum, nothing is
// installed automatically.
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');
const { once } = require('node:events');
const { spawn } = require('node:child_process');
const { updateLocation } = require('../updates.cjs');

// Function = Install Kind
function installKind({ platform = process.platform, env = process.env, packaged = true } = {}) {
  if (!packaged) return 'manual';
  if (platform === 'win32') return env.PORTABLE_EXECUTABLE_FILE ? 'portable' : 'installer';
  if (platform === 'linux' && env.APPIMAGE) return 'appimage';
  return 'manual';
}

// Function = Asset Kind
// Which install kind a release asset is for.
function assetKind(name) {
  const value = String(name || '');
  if (/\.AppImage$/i.test(value)) return 'appimage';
  if (/\.exe$/i.test(value)) return /(?:^|[-_. ])portable(?=$|[-_. ])/i.test(value) ? 'portable' : 'installer';
  return 'manual';
}

// Function = Parse Checksum File
// Reads the sha512 of one file from electron-builder's latest*.yml.
function checksumFromYaml(text, fileName) {
  const lines = String(text || '').split(/\r?\n/);
  let current = '';
  for (const line of lines) {
    const url = /^\s*-?\s*url:\s*(.+?)\s*$/.exec(line);
    if (url) { current = url[1].replace(/^['"]|['"]$/g, ''); continue; }
    const sha = /^\s*sha512:\s*([A-Za-z0-9+/=]{80,100})\s*$/.exec(line);
    if (sha && current === fileName) return `sha512:${sha[1]}`;
  }
  return '';
}

// Function = Check Download URL
function trustedAssetUrl(url, assetName) {
  const location = updateLocation(url);
  return Boolean(location && location.kind === 'download' && location.asset === assetName);
}

// Function = Can Install
// True when this copy can install `update` by itself.
function canInstall(update, kind) {
  return Boolean(update?.updateAvailable && update.downloadMatched && update.assetName && kind !== 'manual'
    && assetKind(update.assetName) === kind && trustedAssetUrl(update.downloadUrl, update.assetName)
    && (update.assetDigest || update.checksumUrl));
}

// Function = Expected Checksum
async function expectedChecksum(update, fetchImpl) {
  if (/^sha256:[0-9a-f]{64}$/.test(update.assetDigest || '')) return update.assetDigest;
  if (!update.checksumUrl) throw new Error('This update has no checksum, so it cannot be installed automatically.');
  const name = update.checksumUrl.split('/').pop();
  if (!trustedAssetUrl(update.checksumUrl, decodeURIComponent(name))) throw new Error('Invalid update checksum URL.');
  const response = await fetchImpl(update.checksumUrl, { signal: AbortSignal.timeout(20000) });
  if (!response.ok) throw new Error(`GitHub returned HTTP ${response.status}`);
  const checksum = checksumFromYaml(await response.text(), update.assetName);
  if (!checksum) throw new Error('This update has no checksum, so it cannot be installed automatically.');
  return checksum;
}

// Function = Download Update
// Saves the package in `directory` and returns its path once its checksum
// matches. Calls onProgress({ received, total }) while downloading.
async function downloadUpdate(update, { fetchImpl, directory, onProgress = () => {}, signal } = {}) {
  if (!trustedAssetUrl(update?.downloadUrl, update?.assetName)) throw new Error('Invalid update download URL');
  if (/[\\/]/.test(update.assetName)) throw new Error('Invalid update file name');
  const checksum = await expectedChecksum(update, fetchImpl);
  const [algorithm, expected] = checksum.split(':');
  fs.mkdirSync(directory, { recursive: true, mode: 0o700 });
  const target = path.join(directory, update.assetName);
  const partial = `${target}.partial`;
  fs.rmSync(partial, { force: true });
  const response = await fetchImpl(update.downloadUrl, { signal });
  if (!response.ok || !response.body) throw new Error(`GitHub returned HTTP ${response.status}`);
  const total = Number(response.headers?.get?.('content-length')) || update.assetSize || 0;
  const hash = crypto.createHash(algorithm);
  const output = fs.createWriteStream(partial, { mode: 0o700 });
  let received = 0;
  try {
    const reader = response.body.getReader();
    for (;;) {
      const { done, value } = await reader.read();
      if (done) break;
      const chunk = Buffer.from(value);
      hash.update(chunk);
      received += chunk.length;
      if (!output.write(chunk)) await once(output, 'drain');
      onProgress({ received, total });
    }
    await new Promise((resolve, reject) => output.end(error => (error ? reject(error) : resolve())));
  } catch (error) {
    output.destroy();
    fs.rmSync(partial, { force: true });
    throw error;
  }
  const actual = hash.digest(algorithm === 'sha512' ? 'base64' : 'hex');
  if (actual !== expected) {
    fs.rmSync(partial, { force: true });
    throw new Error('The downloaded update is damaged (wrong checksum). Try again.');
  }
  fs.rmSync(target, { force: true });
  fs.renameSync(partial, target);
  return target;
}

// Function = Portable Script
// Windows batch file that replaces the portable exe after this app closes.
function portableScript(source, target) {
  for (const value of [source, target]) {
    if (/["%^&|<>\r\n]/.test(value)) throw new Error('The portable exe path contains characters that cannot be updated automatically.');
  }
  return [
    '@echo off',
    'setlocal',
    `set "SRC=${source}"`,
    `set "DST=${target}"`,
    // The portable launcher keeps the exe locked until the app has closed.
    'for /L %%i in (1,1,90) do (',
    '  copy /Y "%SRC%" "%DST%" >nul 2>&1 && goto installed',
    '  ping -n 2 127.0.0.1 >nul',
    ')',
    'exit /b 1',
    ':installed',
    'del "%SRC%" >nul 2>&1',
    'start "" "%DST%"',
    '(goto) 2>nul & del "%~f0"',
    '',
  ].join('\r\n');
}

// Function = Install Update
// Starts the installation of a downloaded package. The caller quits the app
// right after this returns.
function installUpdate(file, kind, { env = process.env, spawnImpl = spawn, directory = path.dirname(file) } = {}) {
  if (!fs.existsSync(file)) throw new Error('Download the update first.');
  if (kind === 'installer') {
    // electron-builder setup: /S silent, --updated keeps the install folder,
    // --force-run starts the app again when it is done.
    spawnImpl(file, ['/S', '--updated', '--force-run'], { detached: true, stdio: 'ignore' }).unref();
    return;
  }
  if (kind === 'portable') {
    const target = env.PORTABLE_EXECUTABLE_FILE;
    if (!target) throw new Error('The portable exe was not found.');
    const script = path.join(directory, 'install-portable-update.cmd');
    fs.writeFileSync(script, portableScript(file, target));
    spawnImpl('cmd.exe', ['/d', '/c', script], { detached: true, stdio: 'ignore', windowsHide: true }).unref();
    return;
  }
  if (kind === 'appimage') {
    const target = env.APPIMAGE;
    if (!target) throw new Error('The AppImage was not found.');
    const staged = `${target}.update`;
    fs.copyFileSync(file, staged);
    fs.chmodSync(staged, 0o755);
    fs.renameSync(staged, target);
    fs.rmSync(file, { force: true });
    // Start it once this copy has closed (it holds the single-instance lock).
    spawnImpl('/bin/sh', ['-c', 'sleep 2; exec "$0"', target], { detached: true, stdio: 'ignore' }).unref();
    return;
  }
  throw new Error('This copy cannot install updates by itself. Download the update from the release page.');
}

module.exports = { installKind, assetKind, canInstall, checksumFromYaml, downloadUpdate, installUpdate, portableScript };
