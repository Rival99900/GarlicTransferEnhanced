// Translatable wording for texts that reach the interface through a variable:
// backend status lines, main-process errors and IPC errors. Added by
// GarlicTransfer Enhanced.
//
// scripts/i18n-keys.cjs adds KEYS and the PATTERNS templates to the catalog,
// so every language translates them like any other interface text.
(function (root, build) {
  const api = build(root);
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.GarlicBackendText = api;
})(typeof window === 'object' ? window : globalThis, function build(root) {
  const translate = source => (root.GarlicI18n?.t ? root.GarlicI18n.t(source) : source);

  // Backend and main-process texts shown as they are.
  const KEYS = Object.freeze([
    'The connection of this PC did not come back within 3 minutes, so the transfer has stopped. The PS5 shows an error, then restarts by itself: this is normal. Start the transfer again once both are connected.',
    'Upload stopped. Uncheck Copy Console Settings on the PS5 and start a new transfer.',
    'You have reached a GarlicSaves usage limit. Check your account for details.',
    // cloud.rs: the backups on GarlicSaves
    'Select saves from a recognized account and game.',
    'This backup exceeds the 25 GB limit.',
    'This file is not a GarlicTransfer backup.',
    'This backup belongs to another game or PS5 account.',
    'Backup integrity check failed.',
    'Could not upload this backup. Check your connection and try again.',
    'Could not download the cloud backup.',
    'This backup is unavailable for this game.',
    'Cloud backup unavailable.',
    // guided.rs and guided_mode.ts: what stops a guided save
    'Choose a valid PS4 or PS5 game.',
    'Sign in to GarlicSaves first.',
    'Each save slot needs its own sce_sys/param.sfo.',
    'The save metadata does not match the selected game.',
    'The downloaded backup does not match the chosen game and PS5 user.',
    'The original save backup is missing.',
    'The original backup has changed. Back up the game again before uploading.',
    'Finish the PS5 download session first.',
    'Choose the ZIP by itself.',
    'Choose one encrypted save for the selected PS4 or PS5 game.',
    'The save worker returned a different save slot.',
    'The save worker returned an invalid save filename.',
    'The receiving PS5 changed. Start again.',
    'Save DB is unavailable on this server or the save was removed.',
    'Authorize GarlicTransfer with your GarlicSaves account again.',
    'Could not open the PS5 download session.',
    'Could not start the original save backup.',
    'A complete original save backup could not be verified.',
    'The PS5 download session is not ready.',
    'The save job failed',
    // poc/dt_pair.py
    'Pairing listener ready. Select GarlicTransfer Pairing on the PS5.',
    'PS5 connected; reading its Data Transfer request.',
    'PS5 connected; asking the key oracle for the pairing keys.',
    // electron/main.cjs, upload that the PS5 ends without reconnecting
    'Saves sent. The PS5 closed Data Transfer, so the transfer is finished.',
    'Saves sent. The PS5 did not reconnect after restarting. Check the save on the PS5.',
    // electron/main.cjs guards
    'Another transfer is still running. Wait for it to finish, or click Cancel.',
    'Finish the current save operation first.',
    'Finish the current save storage operation first.',
    'Wait for the network settings change to finish.',
    'Finish the current transfer first.',
    'Finish the active transfer or save operation before changing network settings.',
    'Discover a console with a valid host ID before pairing',
    'Discover and select a PS5 IPv4 address first',
    'Discover the console firmware before pairing',
    'The console closed the connection before any save data was sent. Please retry Data Transfer.',
    // electron/main.cjs upload watchdog (enhanced/upload_watch.cjs)
    'The PS5 has not answered for a minute. If it asks you to confirm the copy, confirm on the PS5. If it shows an error, or this save is already on the PS5, click Cancel.',
    'The PS5 stopped answering before any save data was sent.',
    'The PS5 ended Data Transfer right after the power button step, before asking for any save (connection closed after 0/24 bytes).',
    // electron/renderer.js, after an upload the PS5 did not take
    'If this save is already on the PS5, the PS5 skips it. Delete it on the PS5 first, with “Replace a save” on the Upload page, then send it again.',
    // electron/youtube_mode.js, personal details in a copied log
    '[hidden]',
    // electron/main.cjs, Settings → Temporary files and update install
    'Finish the current transfer or save operation first.',
    'Choose the saves library folder.',
    'Browse the receiving PS5 to save its console profile before uploading.',
    'Browse the receiving PS5 to save its console profile.',
    'Upload canceled.',
    'Pairing helper failed',
    'Closed the previous upload session: its saves were already sent.',
    // electron/update_prompt.js (its text() is uiText)
    'Install update now: GarlicTransfer Enhanced downloads it, checks it and restarts by itself. Or choose Download Later to continue this session.',
    // electron/enhanced/auto_update.cjs and its IPC handler
    'The update is already being installed.',
    'This copy cannot install updates by itself. Download the update from the release page.',
    'The downloaded update is damaged (wrong checksum). Try again.',
    'This update has no checksum, so it cannot be installed automatically.',
  ]);

  // Texts with values: [pattern of the English text, catalog template].
  // Template placeholders {0}, {1}… take the pattern groups in order.
  const PATTERNS = Object.freeze([
    [/^(?:ValueError: )?The download contains an unsupported encrypted save filename: '(.+)' \(([A-Z]{4}\d{5})\)\.$/,
      'The PS5 sent a save file named {0} ({1}), a name the app does not handle yet. Nothing was changed. Please report it with the activity log.'],
    [/^Downloading entry (\d+) \((\d+)\/(\d+)\)\.$/, 'Downloading entry {0} ({1}/{2}).'],
    [/^Downloaded (\d+) selected entries to (.+)$/, 'Downloaded {0} selected entries to {1}'],
    [/^Metadata ready in .+; found (\d+) previously downloaded saves\. Console is rebooting\.$/,
      'Save list ready ({0} already in the library). The PS5 restarts to close Data Transfer.'],
    [/^Metadata ready in .+; found (\d+) previously downloaded saves\. Existing Data Transfer approval remains active\.$/,
      'Save list ready ({0} already in the library).'],
    [/^Pairing stopped \(EOFError\): key oracle closed the connection without keys \((\d+)\/40 bytes\)$/,
      'Pairing stopped: the key oracle closed the connection without sending keys ({0}/40 bytes). With your own jailbroken PS5 (Use remote oracle off), check that GarlicWorker runs on it at the local oracle IP, or turn Use remote oracle on in Settings → Oracle.'],
    // poc/dt_pair.py 0.5.6: the stalled side is named.
    [/^Pairing stopped \(TimeoutError\): the pairing keys did not arrive within (\d+) min \(GarlicSaves or the key oracle did not answer in time\)$/,
      'Pairing stopped: the pairing keys did not arrive within {0} min. GarlicSaves may be busy or its free queue full: try again later, or give pairing more time in Settings → Pairing waits up to. With your own jailbroken PS5, check that GarlicWorker runs on it.'],
    [/^Pairing stopped \(TimeoutError\): the PS5 stopped sending its pairing request$/,
      'Pairing stopped: the PS5 stopped sending its pairing request. On the PS5, leave Data Transfer, then select GarlicTransfer Pairing again.'],
    // poc/dt_pair.py 0.6.0: the pairing window is really waited for.
    [/^The key oracle sent no keys \(.+\); asking again in (\d+) s\.$/s, 'The key oracle sent no keys; asking again in {0} s.'],
    [/^The PS5 stopped waiting, which is normal after a minute: its request is saved\. Waiting for the pairing keys, up to (\d+) min\.$/,
      'The PS5 stopped waiting, which is normal after a minute: its request is saved. Waiting for the pairing keys, up to {0} min.'],
    [/^The PS5 disconnected too early \(.+\)\. Still listening: select GarlicTransfer Pairing on the PS5 again\.$/s,
      'The PS5 disconnected too early. Still listening: select GarlicTransfer Pairing on the PS5 again.'],
    // 127.0.0.1 is the app's own GarlicSaves relay, not a jailbroken PS5.
    [/^Pairing stopped \(TimeoutError\): the key oracle at 127\.0\.0\.1:\d+ did not answer$/,
      'Pairing stopped: the app could not reach its GarlicSaves relay. Start pairing again; if it happens again, restart the app.'],
    [/^Pairing stopped \(TimeoutError\): the key oracle at (.+) did not answer$/,
      'Pairing stopped: the key oracle at {0} did not answer. With your own jailbroken PS5, check that GarlicWorker runs on it, or turn Use remote oracle on in Settings → Oracle.'],
    [/^Pairing stopped \([A-Za-z]+\): (.+)$/s, 'Pairing stopped: {0}'],
    [/^Pairing exited with status (-?\d+)$/, 'Pairing stopped (status {0}). Return the PS5 to its home screen and try again.'],
    [/^another transfer is already running$/i, 'Another transfer is still running. Wait for it to finish, or click Cancel.'],
    // electron/save_editor.cjs, GarlicSaves jobs
    [/^GarlicSaves has been working on this save for (\d+) min\. Large saves can take a while; Cancel stops waiting\.$/,
      'GarlicSaves has been working on this save for {0} min. Large saves can take a while; Cancel stops waiting.'],
    [/^GarlicSaves stopped answering about this job \((HTTP \d+|timeout|network error)\)\. Nothing was changed on this PC; try again in a few minutes\.$/,
      'GarlicSaves stopped answering about this job ({0}). Nothing was changed on this PC; try again in a few minutes.'],
    [/^GarlicSaves does not take (.+): it is (\d+) MB, and its limit is (\d+) MB per file for now\. Nothing was changed\. Your own jailbroken PS5 has no such limit \(Settings → Oracle\)\.$/,
      'GarlicSaves does not take {0}: it is {1} MB, and its limit is {2} MB per file for now. Nothing was changed. Your own jailbroken PS5 has no such limit (Settings → Oracle).'],
  ]);

  // "Error invoking remote method 'transfer:upload': Error: …" is Electron's
  // wrapper around an error thrown in the main process.
  const IPC_PREFIX = /Error invoking remote method '[^']*':\s*(?:[A-Za-z]*Error:\s*)?/;
  const IPC_INLINE = /Error invoking remote method '[^']*':\s*(?:[A-Za-z]*Error:\s*)?([^\n]*)/g;

  function fill(template, values) {
    return template.replace(/\{(\d+)\}/g, (match, index) => (index < values.length ? String(values[index]) : match));
  }

  // Function = Backend Text
  // Returns the translated wording of one backend or main-process text.
  function text(message) {
    const value = String(message ?? '').replace(IPC_PREFIX, '').trim();
    for (const [pattern, template] of PATTERNS as [RegExp, string][]) {
      const match = pattern.exec(value);
      if (match) return fill(translate(template), match.slice(1));
    }
    return translate(value);
  }

  // Function = Clean Text
  // Rewrites the IPC errors inside an already composed sentence, or the
  // message itself: the errors of Tauri have no wrapper.
  function clean(message) {
    const value = String(message ?? '');
    const cleaned = value.replace(IPC_INLINE, (_match, inner) => text(inner));
    return cleaned === value ? text(value) : cleaned;
  }

  return { KEYS, PATTERNS, templates: () => PATTERNS.map(([, template]) => template), text, clean };
});
