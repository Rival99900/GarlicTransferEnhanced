// "Export a bug report": one ZIP to attach to a GitHub issue. Added by
// GarlicTransfer Enhanced.
//
// The ZIP holds report.txt (app version, system, settings that matter for a
// bug), activity-log.txt and transfer-history.json. Personal details (paths,
// network addresses, console and account IDs, e-mail addresses) are replaced by
// [hidden] before anything is written; the interface also hides the account
// and console names it knows before it sends the log here.
const os = require('node:os');
const zlib = require('node:zlib');
const { redact } = require('./private_text.js');

// Settings worth knowing in a bug report. Everything else (keys, tokens,
// folders, proxy address) stays out.
const SETTING_KEYS = ['uiLanguage', 'uiLayout', 'youtubeMode', 'useRemoteOracle', 'rememberPairing', 'preferIpv6',
  'hardware', 'sourcePort', 'dataPort', 'discoveryPort', 'jbFirmwareLimit'];

// Function = CRC-32
const CRC_TABLE = (() => {
  const table = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    table[n] = c >>> 0;
  }
  return table;
})();
function crc32(buffer) {
  let crc = 0xffffffff;
  for (const byte of buffer) crc = CRC_TABLE[(crc ^ byte) & 0xff] ^ (crc >>> 8);
  return (crc ^ 0xffffffff) >>> 0;
}

// Function = DOS Time
function dosTime(date) {
  const year = Math.max(1980, date.getFullYear());
  return {
    time: (date.getHours() << 11) | (date.getMinutes() << 5) | Math.floor(date.getSeconds() / 2),
    date: ((year - 1980) << 9) | ((date.getMonth() + 1) << 5) | date.getDate(),
  };
}

// Function = Zip
// files: [{ name, data: Buffer|string }]. Deflated entries, UTF-8 names.
function zip(files, now = new Date()) {
  const locals = [];
  const centrals = [];
  let offset = 0;
  const { time, date } = dosTime(now);
  for (const file of files) {
    const name = Buffer.from(file.name, 'utf8');
    const data = Buffer.isBuffer(file.data) ? file.data : Buffer.from(String(file.data), 'utf8');
    const packed = zlib.deflateRawSync(data);
    const crc = crc32(data);
    const local = Buffer.alloc(30);
    local.writeUInt32LE(0x04034b50, 0);
    local.writeUInt16LE(20, 4);
    local.writeUInt16LE(0x0800, 6);
    local.writeUInt16LE(8, 8);
    local.writeUInt16LE(time, 10);
    local.writeUInt16LE(date, 12);
    local.writeUInt32LE(crc, 14);
    local.writeUInt32LE(packed.length, 18);
    local.writeUInt32LE(data.length, 22);
    local.writeUInt16LE(name.length, 26);
    local.writeUInt16LE(0, 28);
    const central = Buffer.alloc(46);
    central.writeUInt32LE(0x02014b50, 0);
    central.writeUInt16LE(20, 4);
    central.writeUInt16LE(20, 6);
    central.writeUInt16LE(0x0800, 8);
    central.writeUInt16LE(8, 10);
    central.writeUInt16LE(time, 12);
    central.writeUInt16LE(date, 14);
    central.writeUInt32LE(crc, 16);
    central.writeUInt32LE(packed.length, 20);
    central.writeUInt32LE(data.length, 24);
    central.writeUInt16LE(name.length, 28);
    central.writeUInt32LE(offset, 42);
    locals.push(local, name, packed);
    centrals.push(central, name);
    offset += local.length + name.length + packed.length;
  }
  const directory = Buffer.concat(centrals);
  const end = Buffer.alloc(22);
  end.writeUInt32LE(0x06054b50, 0);
  end.writeUInt16LE(files.length, 8);
  end.writeUInt16LE(files.length, 10);
  end.writeUInt32LE(directory.length, 12);
  end.writeUInt32LE(offset, 16);
  return Buffer.concat([...locals, directory, end]);
}

// Function = Report Text
function reportText({ app = {}, versions = process.versions, settings = {}, history = [], osModule = os,
  now = new Date() } = {}) {
  const lines = [
    'GarlicTransfer Enhanced bug report',
    `Created: ${now.toISOString()}`,
    '',
    '[App]',
    `Version: ${app.version || 'unknown'}`,
    `Packaged: ${app.packaged ? 'yes' : 'no'}`,
    `Portable: ${app.portable ? 'yes' : 'no'}`,
    `Interface language: ${app.language || 'unknown'}`,
    `Electron: ${versions.electron || '-'}, Chrome: ${versions.chrome || '-'}, Node: ${versions.node || '-'}`,
    '',
    '[System]',
    `OS: ${osModule.type()} ${osModule.release()} (${osModule.platform()} ${osModule.arch()})`,
    `Memory: ${Math.round(osModule.totalmem() / 1024 / 1024 / 1024)} GB`,
    `CPU threads: ${osModule.cpus().length}`,
    `System languages: ${(app.systemLanguages || []).join(', ') || '-'}`,
    '',
    '[Network]',
    ...networkLines(osModule),
    '',
    '[Settings]',
    ...SETTING_KEYS.filter(key => settings[key] !== undefined).map(key => `${key}: ${JSON.stringify(settings[key])}`),
    '',
    '[Last transfers]',
    ...(history.length ? history.slice(0, 10).map(entry =>
      `${entry.finished || '-'} ${entry.kind} ${entry.outcome} (${entry.count} save(s), ${entry.seconds} s)${entry.message ? `: ${entry.message}` : ''}`)
      : ['none']),
  ];
  return `${redact(lines.join('\n'))}\n`;
}

// Function = Network Lines
// Only the kind of each adapter: no address leaves the PC.
function networkLines(osModule) {
  const lines = [];
  for (const [name, addresses] of Object.entries(osModule.networkInterfaces() || {})) {
    const external = (addresses || []).filter(address => !address.internal);
    if (!external.length) continue;
    const families = [...new Set(external.map(address => (address.family === 4 ? 'IPv4' : address.family === 6 ? 'IPv6' : address.family)))];
    lines.push(`${name}: ${families.join(' + ')}`);
  }
  return lines.length ? lines : ['No active network adapter'];
}

// Function = Build Bug Report
// Returns the ZIP as a Buffer.
function buildBugReport({ app, settings, history = [], log = '', versions, osModule, now = new Date() } = {}) {
  const cleanHistory = history.map(entry => ({ ...entry, message: redact(entry.message || '') }));
  return zip([
    { name: 'report.txt', data: reportText({ app, versions, settings, history, osModule, now }) },
    { name: 'activity-log.txt', data: `${redact(log).trimEnd()}\n` },
    { name: 'transfer-history.json', data: `${JSON.stringify(cleanHistory, null, 2)}\n` },
  ], now);
}

module.exports = { buildBugReport, reportText, zip, crc32, SETTING_KEYS };
