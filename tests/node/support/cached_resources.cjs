// T2 (GarlicTransfer Enhanced 0.5.0): one resource loader per test process
// that reads each local file once. A test file builds the full window many
// times; jsdom's 'usable' loader reads every script from disk each time,
// about 40 % of the time spent building a window. Behaviour is unchanged:
// only file: URLs are cached, others go to jsdom's loader.
const fs = require('node:fs');
const { ResourceLoader } = require('jsdom');

class CachedResources extends ResourceLoader {
  constructor() {
    super();
    this.files = new Map();
  }

  fetch(url, options) {
    if (!url.startsWith('file:')) return super.fetch(url, options);
    let body = this.files.get(url);
    if (!body) {
      try {
        body = fs.readFileSync(new URL(url));
      } catch (error) {
        const failed = Promise.reject(error);
        failed.abort = () => {};
        return failed;
      }
      this.files.set(url, body);
    }
    const loaded = Promise.resolve(body);
    loaded.abort = () => {};
    return loaded;
  }
}

let shared = null;
function cachedResources() {
  shared ||= new CachedResources();
  return shared;
}

module.exports = { cachedResources, CachedResources };
