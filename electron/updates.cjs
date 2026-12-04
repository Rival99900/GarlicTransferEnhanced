const { fetchRemote } = require('./proxy.cjs');
const { PROJECT } = require('./enhanced/project.cjs');
const os = require('node:os');

// Releases come from this fork's repository, never from upstream.
const RELEASE_REPOSITORY = PROJECT.updateRepository;
const RELEASE_API = `https://api.github.com/repos/${RELEASE_REPOSITORY}/releases/latest`;
const escapeRegExp = value => value.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const RELEASE_PATH = new RegExp(`^/${RELEASE_REPOSITORY.split('/').map(escapeRegExp).join('/')}/releases/(tag|download)/([^/]+)(?:/([^/]+))?$`);
// "GarlicTransferEnhanced", "GarlicTransfer-Enhanced", "garlic.transfer.enhanced"…
const ASSET_PREFIX = new RegExp(`^${PROJECT.productName.split(/(?=[A-Z])/).map(escapeRegExp).join('[-._ ]?')}(?:[-._ ]|$)`, 'i');

// Function = Read Version
function parseVersion(value) {
  const match = String(value || '').trim().match(/^v?(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?$/);
  if (!match) throw new Error(`Invalid application version: ${value}`);
  return { parts: match.slice(1, 4).map(Number), pre: match[4] || '' };
}

// Function = Compare Versions
function compareVersions(left, right) {
  const a = parseVersion(left);
  const b = parseVersion(right);
  for (let index = 0; index < 3; index++) {
    if (a.parts[index] !== b.parts[index]) return a.parts[index] < b.parts[index] ? -1 : 1;
  }
  if (a.pre === b.pre) return 0;
  if (!a.pre) return 1;
  if (!b.pre) return -1;
  return a.pre < b.pre ? -1 : a.pre > b.pre ? 1 : 0;
}

// Function = Update URL
function updateLocation(value) {
  if (typeof value !== 'string' || value !== value.trim() || /[?#\x00-\x20\x7f\\]/.test(value)) return null;
  try {
    const url = new URL(value);
    if (url.protocol !== 'https:' || url.hostname !== 'github.com' || url.port || url.username || url.password) return null;
    const match = url.pathname.match(RELEASE_PATH);
    if (!match || (match[1] === 'tag' ? match[3] !== undefined : !match[3])) return null;
    const tag = decodeURIComponent(match[2]), asset = match[3] && decodeURIComponent(match[3]);
    if ([tag, asset].some(part => part && /[\/\\\x00-\x1f\x7f]/.test(part))) return null;
    parseVersion(tag);
    return { kind: match[1], tag, asset: asset || '' };
  } catch { return null; }
}

// Function = Check Update URL
function isUpdateUrl(value) { return Boolean(updateLocation(value)); }

// Function = System Architecture
function normalizeArch(value) {
  const arch = String(value || '').toLowerCase();
  if (['x64', 'amd64', 'x86_64'].includes(arch)) return 'x64';
  if (['arm64', 'aarch64'].includes(arch)) return 'arm64';
  if (['ia32', 'x86', 'i386', 'i686'].includes(arch)) return 'ia32';
  return arch;
}

// Function = Detect Architecture
function systemArch(platform) {
  return normalizeArch(platform === process.platform ? os.machine?.() || process.arch : process.arch);
}

// Function = Release Download
function releaseAsset(release, platform, arch, latestVersion, portable = false) {
  const extensions = {
    win32: [/\.exe$/i, /\.msi$/i, /\.zip$/i],
    darwin: [/\.dmg$/i, /\.pkg$/i, /\.zip$/i],
    linux: [/\.AppImage$/i, /\.tar\.gz$/i, /\.zip$/i],
  }[platform];
  if (!extensions || !['x64', 'arm64', 'ia32'].includes(arch) || (platform === 'darwin' && arch === 'ia32')) return null;
  const token = (name, pattern) => new RegExp(`(?:^|[-_. ])(?:${pattern})(?=$|[-_. ])`, 'i').test(name);
  const candidates = [];
  for (const asset of Array.isArray(release.assets) ? release.assets : []) {
    if (!asset || typeof asset.name !== 'string' || !ASSET_PREFIX.test(asset.name)) continue;
    const location = updateLocation(asset.browser_download_url);
    if (!location || location.kind !== 'download' || location.tag !== release.tag_name || location.asset !== asset.name) continue;
    const name = asset.name, format = extensions.findIndex(extension => extension.test(name));
    if (format < 0 || token(name, 'source|sources|src|symbols|debug|resources|patch|update|updates')) continue;
    const versions = [...name.matchAll(/(?:^|[-_. ])v?(\d+\.\d+\.\d+)(?=$|[-_. ])/g)];
    if (versions.some(version => version[1] !== latestVersion.split('-')[0])) continue;
    if (Object.entries({ win32: 'win|win32|windows', darwin: 'mac|macos|darwin', linux: 'linux' })
      .some(([system, pattern]) => system !== platform && token(name, pattern))) continue;
    // Archive filenames need an OS marker; installer formats already identify it.
    if (/\.(?:zip|tar\.gz)$/i.test(name) && !token(name, { win32: 'win|win32|windows', darwin: 'mac|macos|darwin', linux: 'linux' }[platform])) continue;
    const architectures = [
      ['x64', 'x64|amd64|x86_64'], ['arm64', 'arm64|aarch64'], ['ia32', 'ia32|x86(?!_64)|i386|i686'],
    ].filter(([, pattern]) => token(name, pattern)).map(([value]) => value);
    let rank = 0;
    if (token(name, 'universal')) {
      if (platform !== 'darwin') continue;
      rank = 1;
    } else if (architectures.length) {
      if (architectures.length !== 1 || architectures[0] !== arch) continue;
    } else {
      // electron-builder's default unlabelled Setup/AppImage names are x64.
      const legacy = platform === 'win32' ? `${PROJECT.productName}.Setup.${latestVersion}.exe`
        : platform === 'linux' ? `${PROJECT.productName}-${latestVersion}.AppImage` : '';
      if (arch !== 'x64' || name.toLowerCase() !== legacy.toLowerCase()) continue;
    }
    // The portable exe replaces itself in place; the installer updates installed copies.
    const flavour = platform === 'win32' && token(name, 'portable') !== Boolean(portable) ? 1 : 0;
    candidates.push({ asset, rank, flavour, format });
  }
  candidates.sort((a, b) => a.rank - b.rank || a.flavour - b.flavour || a.format - b.format || a.asset.name.localeCompare(b.asset.name));
  return candidates[0]?.asset || null;
}

// Function = Checksum File
// electron-builder publishes latest.yml (Windows installer) and
// latest-linux.yml (AppImage) with the SHA-512 of each package.
function checksumAsset(release, platform) {
  const name = { win32: 'latest.yml', linux: 'latest-linux.yml' }[platform];
  if (!name) return null;
  const asset = (Array.isArray(release.assets) ? release.assets : []).find(item => item?.name === name);
  const location = asset && updateLocation(asset.browser_download_url);
  return location && location.kind === 'download' && location.tag === release.tag_name && location.asset === name ? asset : null;
}

// Function = Asset Digest
// GitHub reports "sha256:<hex>" for every release asset.
function assetDigest(asset) {
  const match = /^sha256:([0-9a-f]{64})$/i.exec(String(asset?.digest || ''));
  return match ? `sha256:${match[1].toLowerCase()}` : '';
}

// Function = Check Updates
async function checkForUpdates(currentVersion, { proxyUrl = '', fetchImpl = (url, options) => fetchRemote(url, options, proxyUrl), platform = process.platform, arch = systemArch(platform), portable = false } = {}) {
  const response = await fetchImpl(RELEASE_API, {
    headers: { Accept: 'application/vnd.github+json', 'User-Agent': `${PROJECT.productName}-Update-Check` },
    signal: AbortSignal.timeout(10000),
  });
  if (!response.ok) throw new Error(`GitHub returned HTTP ${response.status}`);
  const release = await response.json();
  if (!release || typeof release !== 'object' || Array.isArray(release)) throw new Error('GitHub returned an invalid release');
  if (release.draft || release.prerelease) throw new Error('The latest release is not stable');
  const location = updateLocation(release.html_url);
  if (typeof release.tag_name !== 'string' || !location || location.kind !== 'tag' || location.tag !== release.tag_name) {
    throw new Error('GitHub returned an invalid release');
  }
  const latestVersion = release.tag_name.replace(/^v/, '');
  const architecture = normalizeArch(arch), asset = releaseAsset(release, platform, architecture, latestVersion, portable);
  const systemLabel = `${{ win32: 'Windows', darwin: 'macOS', linux: 'Linux' }[platform] || platform} ${{ arm64: 'ARM64', ia32: 'x86' }[architecture] || architecture}`;
  return {
    currentVersion: String(currentVersion).replace(/^v/, ''),
    latestVersion,
    updateAvailable: compareVersions(currentVersion, latestVersion) < 0,
    downloadUrl: asset ? asset.browser_download_url : release.html_url,
    releaseUrl: release.html_url,
    releaseNotes: typeof release.body === 'string' ? release.body : '',
    assetName: asset?.name || '',
    assetSize: Number.isSafeInteger(asset?.size) && asset.size > 0 ? asset.size : 0,
    assetDigest: assetDigest(asset),
    checksumUrl: asset ? checksumAsset(release, platform)?.browser_download_url || '' : '',
    systemLabel,
    downloadMatched: Boolean(asset),
  };
}

module.exports = { checkForUpdates, compareVersions, isUpdateUrl, updateLocation, RELEASE_API, RELEASE_REPOSITORY };
