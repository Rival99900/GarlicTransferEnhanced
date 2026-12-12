// Activity log on disk. Added by GarlicTransfer Enhanced 0.5.0.
//
// The log in the window keeps its last 2,000 lines in memory and is lost when
// the app closes or crashes. This writes every line the main process sends to
// the window into logs/session-<date>.log in the data folder: one file per
// launch, the 10 newest kept, 5 MB at most each. The file stays on this PC;
// the bug report masks personal details before anything leaves it.
//
// The first line marks the start, the last one a clean close. A previous file
// without the close line means the app crashed or was killed: the next start
// offers to report it.

const fs = require('node:fs');
const path = require('node:path');

const KEEP = 10;
const MAX_BYTES = 5 * 1024 * 1024;
const START = '== GarlicTransfer Enhanced session started';
const END = '== Session closed normally';
const NAME = /^session-\d{8}-\d{6}(?:-\d+)?\.log$/;

// Function = Stamp
const pad = value => String(value).padStart(2, '0');
function fileStamp(date) {
  return `${date.getFullYear()}${pad(date.getMonth() + 1)}${pad(date.getDate())}-${pad(date.getHours())}${pad(date.getMinutes())}${pad(date.getSeconds())}`;
}
function lineTime(date) {
  return `${pad(date.getHours())}:${pad(date.getMinutes())}:${pad(date.getSeconds())}`;
}

// Function = Session Files
// Log files of this folder, newest first.
function sessionFiles(dir) {
  try {
    return fs.readdirSync(dir).filter(name => NAME.test(name)).sort().reverse();
  } catch {
    return [];
  }
}

// Function = Line Text
// One readable line for an event the main process sends to the window.
function lineText(type, detail = {}) {
  if (type === 'log') return String(detail.message ?? '');
  if (type === 'status') return `[status] ${detail.message ?? ''}`;
  if (type === 'error') return `[error] ${detail.message ?? detail.error ?? ''}`;
  if (type === 'done') return `[done] ${detail.message ?? 'finished'}`;
  if (type === 'crash') return `[crash] ${detail.message ?? ''}`;
  return '';
}

// Function = Open Session Log
function openSessionLog(dir, { version = '', now = () => new Date(), keep = KEEP, maxBytes = MAX_BYTES } = {}) {
  fs.mkdirSync(dir, { recursive: true });
  const previousName = sessionFiles(dir)[0] || null;
  let previous = null;
  if (previousName) {
    try {
      const text = fs.readFileSync(path.join(dir, previousName), 'utf8');
      const lastLine = text.trimEnd().split('\n').pop() || '';
      previous = { name: previousName, file: path.join(dir, previousName), crashed: !lastLine.startsWith(END) };
    } catch {
      previous = null;
    }
  }
  const started = now();
  let name = `session-${fileStamp(started)}.log`;
  for (let n = 2; fs.existsSync(path.join(dir, name)); n++) name = `session-${fileStamp(started)}-${n}.log`;
  const file = path.join(dir, name);
  let written = 0;
  let full = false;
  let closed = false;
  const raw = text => {
    if (closed) return;
    try {
      fs.appendFileSync(file, text);
      written += Buffer.byteLength(text);
    } catch { /* a full or read-only disk must not stop a transfer */ }
  };
  raw(`${START} ${started.toISOString()} (version ${version})\n`);
  for (const old of sessionFiles(dir).slice(keep)) {
    try { fs.rmSync(path.join(dir, old), { force: true }); } catch { /* still open elsewhere */ }
  }

  function write(type, detail) {
    if (full || closed) return;
    const text = lineText(type, detail);
    if (!text) return;
    const line = `${lineTime(now())} ${text.replace(/\r?\n/g, '\n         ')}\n`;
    if (written + Buffer.byteLength(line) > maxBytes) {
      full = true;
      raw(`${lineTime(now())} [log] This file reached ${Math.round(maxBytes / 1048576)} MB; the rest of the session is only in the window.\n`);
      return;
    }
    raw(line);
  }

  function close() {
    if (closed) return;
    raw(`${END} ${now().toISOString()}\n`);
    closed = true;
  }

  return { file, dir, previous, write, close };
}

// Function = Read Tail
// The last bytes of a log file (for the bug report), or ''.
function readTail(file, bytes = 2_000_000) {
  try {
    const size = fs.statSync(file).size;
    const fd = fs.openSync(file, 'r');
    try {
      const length = Math.min(size, bytes);
      const buffer = Buffer.alloc(length);
      fs.readSync(fd, buffer, 0, length, size - length);
      return buffer.toString('utf8');
    } finally {
      fs.closeSync(fd);
    }
  } catch {
    return '';
  }
}

module.exports = { openSessionLog, sessionFiles, lineText, readTail, START, END, KEEP, MAX_BYTES };
