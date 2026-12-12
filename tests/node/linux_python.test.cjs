// GarlicTransfer Enhanced 0.5.0: a clear message when Linux lacks Python modules.
const test = require('node:test');
const assert = require('node:assert/strict');
const { checkLinuxPython, packageManager, installCommand } = require('../../electron/enhanced/linux_python.cjs');

test('the distribution decides the package manager', () => {
  assert.equal(packageManager('ID=ubuntu\nID_LIKE=debian\n'), 'apt');
  assert.equal(packageManager('ID="fedora"\n'), 'dnf');
  assert.equal(packageManager('ID=steamos\nID_LIKE=arch\n'), 'pacman');
  assert.equal(packageManager('ID="opensuse-tumbleweed"\nID_LIKE="opensuse suse"\n'), 'zypper');
  assert.equal(packageManager('ID=nixos\n'), null);
  assert.equal(installCommand('apt', ['cryptography']), 'sudo apt install python3-cryptography');
  assert.equal(installCommand('pacman', ['python', 'cryptography', 'psutil']), 'sudo pacman -S python python-cryptography python-psutil');
  assert.equal(installCommand(null, ['psutil']), 'python3 -m pip install --user psutil');
});

test('python3 with every module: nothing to say; a missing module or python3 is named', () => {
  const ok = checkLinuxPython({ run: () => ({ status: 0, stdout: '\n' }), readFile: () => 'ID=ubuntu\n' });
  assert.equal(ok, null);
  assert.deepEqual(checkLinuxPython({ run: () => ({ status: 0, stdout: 'psutil\n' }), readFile: () => 'ID=ubuntu\n' }),
    { missing: ['psutil'], command: 'sudo apt install python3-psutil' });
  assert.deepEqual(checkLinuxPython({ run: () => ({ error: new Error('ENOENT') }), readFile: () => 'ID=fedora\n' }),
    { missing: ['python'], command: 'sudo dnf install python3 python3-cryptography python3-psutil' });
});

test('the real python3 of this machine answers', () => {
  const result = checkLinuxPython();
  assert.ok(result === null || Array.isArray(result.missing));
});
