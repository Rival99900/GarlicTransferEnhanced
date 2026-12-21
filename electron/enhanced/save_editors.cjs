// GarlicTransfer Enhanced 0.6.0: the Save Editor page (main process).
//
// The editors themselves are Python modules in save-editors/ (one folder per
// game, see save-editors/README.md), started through save-editors/run.py.
// This module only:
//   - runs them (list, inspect, apply, catalog) and returns their JSON;
//   - copies the files an edit is about to change into
//     <userData>/save-editor/backups/<editor>/<time>/ first;
//   - keeps a log of its own (<userData>/logs/save-editor.log), apart from
//     the activity log of transfers, that the bug report can include;
//   - finds the folder of a game's save inside a decrypted workspace.
const fs = require('node:fs');
const fsPromises = require('node:fs/promises');
const path = require('node:path');
const { spawn } = require('node:child_process');

const LOG_LIMIT = 512 * 1024;
const RUN_TIMEOUT_MS = 120000;
const FIND_DEPTH = 4;
// The files the editors read: Dark Souls (userdata), Elden Ring and
// Nightreign (memory.dat), Lies of P (ue4savegame.ps4.sav, .dpx.sav).
const SAVE_FILE = /^(?:userdata\d+|memory\.dat|ue4savegame\..+\.sav)$/i;
const BACKUP_FILE = /^backup\d+$/i;
const FILTERS = {
  'memory.dat': { name: 'memory.dat', extensions: ['dat'] },
  ue4savegame: { name: 'ue4savegame', extensions: ['sav'] },
};

// Function = Save Editor Service
function createSaveEditors({ python, resourceRoot, userData, env = () => process.env, spawnImpl = spawn, now = () => new Date() }) {
  const runner = path.join(resourceRoot, 'save-editors', 'run.py');
  const logFile = path.join(userData, 'logs', 'save-editor.log');
  const backupRoot = path.join(userData, 'save-editor', 'backups');
  let catalogue = null;

  // Function = Log
  function log(line) {
    try {
      fs.mkdirSync(path.dirname(logFile), { recursive: true });
      try {
        if (fs.statSync(logFile).size > LOG_LIMIT) fs.renameSync(logFile, `${logFile}.1`);
      } catch { /* first line */ }
      fs.appendFileSync(logFile, `${now().toISOString()} ${line}\n`);
    } catch { /* the log never stops an edit */ }
  }

  // Function = Read Log
  function readLog(limit = 200000) {
    try {
      const text = fs.readFileSync(logFile, 'utf8');
      return text.length > limit ? text.slice(-limit) : text;
    } catch { return ''; }
  }

  // Function = Run
  function run(args, input) {
    return new Promise((resolve, reject) => {
      const child = spawnImpl(python, [runner, ...args], {
        cwd: path.dirname(runner), env: { ...env(), PYTHONUTF8: '1', PYTHONDONTWRITEBYTECODE: '1' }, windowsHide: true,
      });
      let stdout = '';
      let stderr = '';
      const timer = setTimeout(() => { child.kill(); reject(new Error('The save editor did not answer in time.')); }, RUN_TIMEOUT_MS);
      child.stdout.on('data', chunk => { stdout += chunk; });
      child.stderr.on('data', chunk => { stderr += chunk; });
      child.on('error', error => { clearTimeout(timer); reject(error); });
      child.on('close', () => {
        clearTimeout(timer);
        let answer = null;
        try { answer = JSON.parse(stdout.trim().split('\n').pop() || 'null'); } catch { /* below */ }
        if (answer?.ok) return resolve(answer.result);
        const message = answer?.error || stderr.trim().split('\n').pop() || 'The save editor stopped without an answer.';
        reject(new Error(message));
      });
      if (input !== undefined) child.stdin.end(JSON.stringify(input));
      else child.stdin.end();
    });
  }

  // Function = Editors
  async function editors() {
    if (!catalogue) catalogue = await run(['list']);
    return catalogue;
  }

  // Function = Known Editor
  async function knownEditor(id) {
    const list = await editors();
    const editor = list.groups.flatMap(group => group.editors).find(item => item.id === id);
    if (!editor) throw new Error('Unknown save editor.');
    return editor;
  }

  // Function = Files Of
  // The files an edit may write. A userdata file opens its whole folder, so
  // the files around it count too; a renamed file is alone.
  async function filesOf(target) {
    const stat = await fsPromises.stat(target);
    if (stat.isFile() && !/^userdata\d+$/i.test(path.basename(target))) return [target];
    const folder = stat.isFile() ? path.dirname(target) : target;
    const names = await fsPromises.readdir(folder);
    return names.filter(name => SAVE_FILE.test(name) || BACKUP_FILE.test(name)).map(name => path.join(folder, name));
  }

  // Function = Back Up
  async function backUp(editorId, target) {
    const stamp = now().toISOString().replace(/[:.]/g, '-');
    const folder = path.join(backupRoot, editorId, stamp);
    await fsPromises.mkdir(folder, { recursive: true });
    for (const file of await filesOf(target)) await fsPromises.copyFile(file, path.join(folder, path.basename(file)));
    return folder;
  }

  // Function = Inspect
  async function inspect({ editor, target }) {
    await knownEditor(editor);
    try {
      const result = await run(['inspect', editor, String(target)]);
      log(`[${editor}] opened ${path.basename(String(target))}: ${result.characters.length} character(s)`);
      return result;
    } catch (error) {
      log(`[${editor}] could not open ${path.basename(String(target))}: ${error.message}`);
      throw error;
    }
  }

  // Function = Apply
  async function apply({ editor, target, changes }) {
    await knownEditor(editor);
    const backup = await backUp(editor, String(target));
    try {
      const result = await run(['apply', editor, String(target)], changes || {});
      log(`[${editor}] saved ${result.written.join(', ')} (backup in ${backup}): ${result.changes.join('; ') || 'no change'}`);
      return { ...result, backup };
    } catch (error) {
      log(`[${editor}] could not save: ${error.message}`);
      throw error;
    }
  }

  // Function = Find Save Folder
  // In a decrypted workspace, the folder that holds the game's save files (the workspace itself, or a folder a few levels down).
  async function findSaveFolder(root) {
    const queue = [{ folder: String(root), depth: 0 }];
    while (queue.length) {
      const { folder, depth } = queue.shift();
      let entries;
      try { entries = await fsPromises.readdir(folder, { withFileTypes: true }); } catch { continue; }
      if (entries.some(entry => entry.isFile() && SAVE_FILE.test(entry.name))) return folder;
      if (depth < FIND_DEPTH) {
        for (const entry of entries) if (entry.isDirectory() && !entry.isSymbolicLink()) queue.push({ folder: path.join(folder, entry.name), depth: depth + 1 });
      }
    }
    return null;
  }

  return { editors, inspect, apply, catalog: async ({ editor }) => { await knownEditor(editor); return run(['catalog', editor]); },
    findSaveFolder, readLog, log, logFile, backupRoot };
}

// Function = Register
function registerSaveEditors({ ipcMain, dialog, shell, BrowserWindow, service }) {
  ipcMain.handle('save-editors:list', () => service.editors());
  ipcMain.handle('save-editors:inspect', (_event, options) => service.inspect(options || {}));
  ipcMain.handle('save-editors:apply', (_event, options) => service.apply(options || {}));
  ipcMain.handle('save-editors:catalog', (_event, options) => service.catalog(options || {}));
  ipcMain.handle('save-editors:find', (_event, root) => service.findSaveFolder(root));
  ipcMain.handle('save-editors:log', () => service.readLog());
  ipcMain.handle('save-editors:note', (_event, line) => { service.log(String(line || '').slice(0, 500)); });
  ipcMain.handle('save-editors:show-backups', () => shell.openPath(service.backupRoot));
  ipcMain.handle('save-editors:choose', async (event, { file = false, kind = '' } = {}) => {
    const window = BrowserWindow.fromWebContents(event.sender);
    const result = await dialog.showOpenDialog(window, {
      title: file ? `Choose the decrypted ${kind || 'save'} file` : 'Choose the decrypted save folder',
      properties: file ? ['openFile'] : ['openDirectory'],
      // userdata files have no extension: every file is shown for them.
      ...(file ? { filters: [...(FILTERS[kind] ? [FILTERS[kind]] : []), { name: 'All files', extensions: ['*'] }] } : {}),
    });
    return result.canceled ? null : result.filePaths[0];
  });
}

module.exports = { createSaveEditors, registerSaveEditors };
