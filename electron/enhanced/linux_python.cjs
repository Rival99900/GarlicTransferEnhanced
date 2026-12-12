// Python check on Linux. Added by GarlicTransfer Enhanced 0.5.0.
//
// Windows and macOS builds carry their own Python; the .deb and the AppImage
// use the system python3, which may lack the cryptography or psutil module.
// Without this check the first transfer failed with "No module named …" in
// the log. At start-up the app asks python3 once and, if something is
// missing, says which command installs it on this distribution.

const fs = require('node:fs');
const { spawnSync } = require('node:child_process');

const MODULES = ['cryptography', 'psutil'];
const PACKAGES = {
  apt: { cryptography: 'python3-cryptography', psutil: 'python3-psutil', python: 'python3' },
  dnf: { cryptography: 'python3-cryptography', psutil: 'python3-psutil', python: 'python3' },
  pacman: { cryptography: 'python-cryptography', psutil: 'python-psutil', python: 'python' },
  zypper: { cryptography: 'python3-cryptography', psutil: 'python3-psutil', python: 'python3' },
};

// Function = Package Manager
// From /etc/os-release (ID and ID_LIKE): apt, dnf, pacman, zypper or null.
function packageManager(osRelease = '') {
  const ids = (osRelease.match(/^(?:ID|ID_LIKE)=(.*)$/gm) || []).join(' ').replace(/^(?:ID|ID_LIKE)=/gm, '').replace(/"/g, '').toLowerCase();
  if (/\b(debian|ubuntu|mint|pop|elementary|zorin|raspbian|kali)\b/.test(ids)) return 'apt';
  if (/\b(fedora|rhel|centos|rocky|almalinux|nobara)\b/.test(ids)) return 'dnf';
  if (/\b(arch|manjaro|endeavouros|cachyos|steamos)\b/.test(ids)) return 'pacman';
  if (/\b(opensuse|suse|sles)\b/.test(ids)) return 'zypper';
  return null;
}

// Function = Install Command
function installCommand(manager, missing) {
  const names = PACKAGES[manager];
  if (!names) return `python3 -m pip install --user ${missing.filter(name => name !== 'python').join(' ') || 'cryptography psutil'}`;
  const packages = missing.map(name => names[name]);
  const verb = { apt: 'sudo apt install', dnf: 'sudo dnf install', pacman: 'sudo pacman -S', zypper: 'sudo zypper install' }[manager];
  return `${verb} ${packages.join(' ')}`;
}

// Function = Check Linux Python
// Returns null when python3 and its modules are there, otherwise
// { missing: ['python'] | ['cryptography', 'psutil'…], command }.
function checkLinuxPython({ python = 'python3', run = spawnSync, readFile = fs.readFileSync } = {}) {
  const script = `import importlib.util,sys\nprint(",".join(m for m in ${JSON.stringify(MODULES)} if importlib.util.find_spec(m) is None))`;
  const result = run(python, ['-c', script], { encoding: 'utf8', timeout: 15000 });
  let missing;
  if (result.error || result.status !== 0) missing = ['python'];
  else missing = String(result.stdout || '').trim().split(',').filter(Boolean);
  if (!missing.length) return null;
  let osRelease = '';
  try { osRelease = readFile('/etc/os-release', 'utf8'); } catch { osRelease = ''; }
  const manager = packageManager(osRelease);
  const needed = missing.includes('python') ? ['python', ...MODULES] : missing;
  return { missing, command: installCommand(manager, needed) };
}

module.exports = { checkLinuxPython, packageManager, installCommand, MODULES };
