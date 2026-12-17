// Chromebook detection. Added by GarlicTransfer Enhanced 0.5.5 (A10).
//
// Linux apps on ChromeOS run in a container ("penguin") behind ChromeOS's own
// network (100.115.92.x). The app's search does not reach the home network
// and the PS5 cannot connect back, like a virtual machine behind NAT, so the
// app says it at once instead of after a failed search.

const fs = require('node:fs');
const os = require('node:os');

// Function = Is ChromeOS
function isChromeOs({ platform = process.platform, exists = fs.existsSync, hostname = os.hostname, interfaces = os.networkInterfaces } = {}) {
  if (platform !== 'linux') return false;
  if (exists('/dev/.cros_milestone') || exists('/opt/google/cros-containers')) return true;
  const addresses = Object.values(interfaces() || {}).flat().filter(Boolean);
  const crostini = addresses.some(item => !item.internal && String(item.address).startsWith('100.115.92.'));
  return crostini || (hostname() === 'penguin' && addresses.some(item => String(item.address).startsWith('100.115.')));
}

module.exports = { isChromeOs };
