// Settings of the packages that only a real macOS or Windows would show wrong.
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const read = name => require(`../../src-tauri/${name}`).bundle;

test('the macOS dmg opens without a license to accept', () => {
  // hdiutil waits for an answer then, and the automatic update cannot open it.
  assert.equal(read('tauri.conf.json').licenseFile, undefined);
  assert.equal(read('tauri.macos.conf.json').licenseFile, undefined);
});

test('the workflows use the Rust of rust-toolchain.toml', () => {
  const file = name => fs.readFileSync(path.join(__dirname, '../..', name), 'utf8');
  const [, channel] = /^channel = "([\d.]+)"$/m.exec(file('rust-toolchain.toml'));
  const used = [...file('.github/workflows/linux.yml').matchAll(/dtolnay\/rust-toolchain@(\S+)/g)].map(match => match[1]);
  assert.deepEqual([...new Set(used)], [channel]);
});

test('each platform is published alone, once built and checked', () => {
  const workflow = fs.readFileSync(path.join(__dirname, '../../.github/workflows/build.yml'), 'utf8');
  const needs = Object.fromEntries([...workflow.matchAll(/^  publish-(\w+):\n    needs: \[([^\]]+)\]/gm)].map(match => [match[1], match[2].split(', ')]));
  assert.deepEqual(needs, {
    windows: ['build-windows', 'smoke-windows'], linux: ['build-linux'], chromebook: ['build-chromebook'],
    macos: ['build-macos'], android: ['build-android'], ios: ['build-ios'],
  });
});

test('one platform can be built and published again without the others', () => {
  const workflow = fs.readFileSync(path.join(__dirname, '../../.github/workflows/build.yml'), 'utf8');
  const only = [...workflow.matchAll(/^  build-(\w+):\n(?:.+\n)*?    if: (.+)$/gm)].map(match => [match[1], /fromJSON\('(.+?)'\)/.exec(match[2])?.[1]]);
  assert.deepEqual(only.map(([name, list]) => [name, JSON.parse(list)]), ['linux', 'chromebook', 'windows', 'macos', 'ios', 'android'].map(name => [name, ['', 'all', name, ...(['macos', 'ios'].includes(name) ? ['apple'] : [])]]));
});

test('the jobs that got no Mac are asked again, each in its turn', { skip: process.platform === 'win32' }, () => {
  const folder = fs.mkdtempSync(path.join(require('node:os').tmpdir(), 'gte-ask-again-'));
  // [id, machine, name, message]; `gh` answers what the --jq of the script would give.
  const ask = (jobs, { files = '', attempt = 1 } = {}) => {
    const answers = jobs.map(([id, , , message]) => `*checks/${id}/annotations*) echo '${message}' ;;`).join('\n');
    fs.writeFileSync(path.join(folder, 'gh'), `#!/bin/bash\ncase "$*" in\n*POST*) echo "$4" > '${folder}/asked' ;;\n${answers}\n*release*) printf '${files}' ;;\n*jobs*) printf '${jobs.map(job => job.slice(0, 3).join('\\t')).join('\\n')}\\n' ;;\nesac\n`, { mode: 0o755 });
    fs.rmSync(path.join(folder, 'asked'), { force: true });
    const { status, stderr } = require('node:child_process').spawnSync('bash', [path.join(__dirname, '../../.github/scripts/ask-again.sh')], { encoding: 'utf8', env: { ...process.env, PATH: `${folder}:${process.env.PATH}`, RUN: 'run', CHECKS: 'checks', JOBS: 'jobs', RELEASE: 'release', ATTEMPT: String(attempt) } });
    assert.equal(status, 0, stderr);
    return fs.existsSync(path.join(folder, 'asked')) ? fs.readFileSync(path.join(folder, 'asked'), 'utf8').trim() : '';
  };
  const lost = 'The job was not acquired by Runner of type hosted';
  const linux = [1, 'yes', 'build-linux', ''];
  const mac = [2, 'no', 'build-macos', lost];
  const ios = [3, 'no', 'build-ios / build', '']; // copied from the attempt before: no message
  try {
    assert.equal(ask([mac, ios]), 'run/rerun-failed-jobs');
    assert.deepEqual([1, 2].map(attempt => ask([linux, mac, ios], { attempt })), ['jobs/3/rerun', 'jobs/2/rerun']);
    assert.equal(ask([mac, ios], { files: 'app.dmg' }), 'jobs/3/rerun');
    assert.equal(ask([mac, ios], { files: 'app.dmg app.ipa' }), '');
    assert.equal(ask([linux]), '');
    assert.equal(ask([[2, 'no', 'build-macos', 'The run was canceled by somebody.'], ios]), '');
  } finally { fs.rmSync(folder, { recursive: true, force: true }); }
});

test('a build starts again after a failed download, never after a real error', { skip: process.platform === 'win32' }, () => {
  const folder = fs.mkdtempSync(path.join(require('node:os').tmpdir(), 'gte-build-app-'));
  const run = (message, fails) => {
    fs.writeFileSync(path.join(folder, 'tries'), '');
    fs.writeFileSync(path.join(folder, 'npx'), `#!/bin/sh\necho x >> "${folder}/tries"\n[ "$(wc -l < "${folder}/tries")" -gt ${fails} ] && exit 0\necho '${message}'\nexit 1\n`, { mode: 0o755 });
    const { status } = require('node:child_process').spawnSync('bash', [path.join(__dirname, '../../.github/scripts/build-app.sh')], { env: { ...process.env, PATH: `${folder}:${process.env.PATH}`, PAUSE: '0' } });
    return [status, fs.readFileSync(path.join(folder, 'tries'), 'utf8').trim().split('\n').length];
  };
  try {
    assert.deepEqual(run('failed to bundle project: `http status: 502`', 1), [0, 2]);
    assert.deepEqual(run('failed to bundle project: `http status: 502`', 9), [1, 4]);
    assert.deepEqual(run('error[E0308]: mismatched types', 1), [1, 1]);
  } finally { fs.rmSync(folder, { recursive: true, force: true }); }
});
