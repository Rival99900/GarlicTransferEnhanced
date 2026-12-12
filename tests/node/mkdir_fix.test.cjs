const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { install, missingLevels } = require('../../electron/enhanced/mkdir_fix.cjs');

// A copy of node:fs whose recursive mkdir fails like Node 22 on Windows.
function brokenFs() {
  const copy = { ...fs, promises: { ...fs.promises } };
  const fail = () => Object.assign(new Error("ENOENT: no such file or directory, mkdir '\\\\?'"), { code: 'ENOENT' });
  copy.mkdirSync = function (target, options) {
    if (options?.recursive) throw fail();
    return fs.mkdirSync(target, options);
  };
  copy.mkdir = function (target, options, callback) {
    if (options?.recursive) return process.nextTick(callback, fail());
    return fs.mkdir(target, options, callback);
  };
  copy.promises.mkdir = async (target, options) => {
    if (options?.recursive) throw fail();
    return fs.promises.mkdir(target, options);
  };
  return copy;
}

test('mkdir fix is only installed on Windows unless forced', () => {
  const copy = brokenFs();
  assert.equal(install({ fileSystem: copy, platform: 'linux' }), false);
  assert.equal(install({ fileSystem: copy, platform: 'win32' }), true);
  assert.equal(install({ fileSystem: copy, platform: 'win32' }), false, 'installed once');
});

test('a failing recursive mkdir falls back to one level at a time', async t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'gte-mkdir-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const copy = brokenFs();
  install({ fileSystem: copy, force: true });

  copy.mkdirSync(path.join(root, 'a', 'b'), { recursive: true });
  assert.ok(fs.statSync(path.join(root, 'a', 'b')).isDirectory());
  copy.mkdirSync(path.join(root, 'a', 'b'), { recursive: true });

  await copy.promises.mkdir(path.join(root, 'c', 'd'), { recursive: true });
  assert.ok(fs.statSync(path.join(root, 'c', 'd')).isDirectory());
  assert.equal(await copy.promises.mkdir(root, { recursive: true }), undefined, 'an existing folder is fine');

  await new Promise((resolve, reject) => copy.mkdir(path.join(root, 'e', 'f'), { recursive: true },
    error => (error ? reject(error) : resolve())));
  assert.ok(fs.statSync(path.join(root, 'e', 'f')).isDirectory());

  fs.writeFileSync(path.join(root, 'file'), '');
  await assert.rejects(copy.promises.mkdir(path.join(root, 'file', 'x'), { recursive: true }), /ENOENT/,
    'a real failure keeps the original error');
});

test('missing levels stop at the first existing folder', () => {
  const levels = missingLevels(path.join('/base', 'x', 'y'), folder => folder === path.resolve('/base'));
  assert.deepEqual(levels, [path.resolve('/base/x'), path.resolve('/base/x/y')]);
});
