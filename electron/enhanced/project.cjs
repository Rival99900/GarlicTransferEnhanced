// Identity of this build. GarlicTransferEnhanced is a fork of
// earthonion/GarlicTransfer: keep every fork-specific name, link and update
// source here so merges from upstream touch as few files as possible.

const PROJECT = Object.freeze({
  // Executable, data folder and installer names (no spaces).
  productName: 'GarlicTransferEnhanced',
  // Name shown to people.
  displayName: 'GarlicTransfer Enhanced',
  // GitHub repository that publishes this fork's releases ("owner/name").
  updateRepository: 'Rival99900/GarlicTransferEnhanced',
  // Upstream project this fork follows.
  upstreamRepository: 'earthonion/GarlicTransfer',
  // Upstream release this build is based on.
  upstreamVersion: '0.4.22',
  // userData folder names of the official app, used once to import settings.
  // Electron names the folder after package.json "name" ("garlic-transfer").
  upstreamUserDataNames: Object.freeze(['garlic-transfer', 'GarlicTransfer']),
});

// Support links shown in Settings. The renderer only sends an id, never a URL.
const SUPPORT_LINKS = Object.freeze([
  Object.freeze({
    id: 'rival960',
    label: 'Rival960 on Ko-fi',
    detail: 'GarlicTransfer Enhanced',
    url: 'https://ko-fi.com/rival960',
  }),
  Object.freeze({
    id: 'earthonion',
    label: 'earthonion on Ko-fi',
    detail: 'GarlicTransfer and GarlicSaves hosting',
    url: 'https://ko-fi.com/earthonion',
  }),
  Object.freeze({
    id: 'garlicsaves-priority',
    label: 'GarlicSaves priority queue',
    detail: 'Faster volunteer worker jobs',
    url: 'https://garlicsaves.com/donate/priority',
  }),
  Object.freeze({
    id: 'repository',
    label: 'Source code and releases',
    detail: PROJECT.updateRepository,
    url: `https://github.com/${PROJECT.updateRepository}`,
  }),
]);

// Links that are not in the support list (Help page).
const OTHER_LINKS = Object.freeze([
  Object.freeze({ id: 'issues', url: `https://github.com/${PROJECT.updateRepository}/issues/new` }),
]);

function supportLink(id) {
  return SUPPORT_LINKS.find(link => link.id === id) || OTHER_LINKS.find(link => link.id === id) || null;
}

// Function = About Information
function aboutInfo(version) {
  return {
    displayName: PROJECT.displayName,
    version: String(version || ''),
    upstreamRepository: PROJECT.upstreamRepository,
    upstreamVersion: PROJECT.upstreamVersion,
    updateRepository: PROJECT.updateRepository,
  };
}

// Function = Public Support Links
// The renderer gets labels and ids; main.cjs keeps the URLs.
function publicSupportLinks() {
  return SUPPORT_LINKS.map(({ id, label, detail }) => ({ id, label, detail }));
}

module.exports = { PROJECT, SUPPORT_LINKS, supportLink, aboutInfo, publicSupportLinks };
