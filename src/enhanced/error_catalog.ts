// Error catalogue. Added by GarlicTransfer Enhanced 0.5.0.
//
// The backend (poc/dt_*.py) and the main process stop with about 300
// different English messages; most reached the log as they are, with nothing
// to say what to do. Each message family here gets a plain title and the steps
// to follow, in the interface language. Its code (GTE-NET-03…) is internal:
// it groups errors in the History statistics and stays in the technical
// details of the log, never in what people read.
// The original message stays in the log under "Show technical details", and
// PS5 codes (NW-…, CE-…) keep their own window (ps5_errors.js).
//
// Rules are tried in order, the most precise first. A message no rule knows
// gets no code: the log shows it as before.
(function (root, factory) {
  const api = factory();
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.GarlicErrorCatalog = api;
})(typeof window !== 'undefined' ? window : globalThis, function () {
  'use strict';

  // Marks the texts for scripts/i18n-keys.cjs; translated when shown.
  const t = text => text;
  const HELP_NETWORK = t('Help → “The PS5 is not found?” checks this PC\'s network and firewall.');
  const REPORT = t('If it comes back, use Help → Report a problem: it sends the log.');

  const RULES = [
    // GarlicSaves and the key oracle
    // Before GS-01: "GarlicSaves: <reason> (key oracle closed …)" names the cause.
    // GarlicSaves closed its free queue on 12/12/2026 (enhanced/free_queue.cjs).
    // Issues #41 / #95: 0x6 without a power prompt when the PS5 user is not signed in to PSN.
    { code: 'GTE-PS5-06', family: 'ps5',
      match: /rejected Data Transfer with result 0x6\b|refused without asking for the power button/i,
      title: t('The PS5 user is not signed in to PSN'),
      steps: [t('The PS5 refused without asking for the power button (result 0x6).'),
        t('On the PS5, sign this user in to PSN. On firmware 14.00 to 14.21, signing in asks for a system update.'),
        t('Then browse again.')] },
    { code: 'GTE-GS-05', family: 'garlicsaves',
      match: /(?:closed|suspended) its free queue|free queue (?:is |has been )?suspended|GarlicSaves[^\n]*(?:suspend|until further notice)/i,
      title: t('The GarlicSaves free queue is closed'),
      steps: [t('GarlicSaves takes no free jobs for now: nothing is wrong with your PS5 or your PC.'),
        t('To keep transferring: a Priority Queue subscription (Settings → GarlicSaves Priority Queue), or a jailbroken PS5 as local oracle (Settings → Oracle → Set up a jailbroken PS5).'),
        t('Help → “The GarlicSaves free queue: closed or open?” shows its state live and explains each option.')] },
    // The free allowance of GarlicSaves: PPR keys (15 in 12 hours) and save jobs.
    { code: 'GTE-GS-06', family: 'garlicsaves',
      match: /used your free GarlicSaves jobs for today|reached a GarlicSaves usage limit|Free PPR (?:limit|derivations)|free pairing allowance on this network|\b(?:daily|per[- ]day)\b[^\n]{0,60}\b(?:limit|quota)\b/i,
      title: t('Your free GarlicSaves allowance is used'),
      steps: [t('Pairing and transfers use PPR keys: 15 are free every 12 hours for now. The Account page of GarlicSaves shows what is left.'),
        t('Try again in a few hours, or take a Priority Queue (Settings → GarlicSaves Priority Queue), or use a jailbroken PS5 as local oracle.')] },
    // One file above what GarlicSaves takes: only another worker can do it.
    { code: 'GTE-GS-07', family: 'garlicsaves',
      match: /GarlicSaves does not take .+ MB per file|File too large: /i,
      title: t('This save is too large for GarlicSaves'),
      steps: [t('Your own jailbroken PS5 has no such limit: Settings → Oracle → Set up a jailbroken PS5.'),
        t('Or try again later: only GarlicSaves can raise its limit.')] },
    { code: 'GTE-GS-04', family: 'garlicsaves',
      match: /GarlicSaves did not take the job|not taking free jobs|Free submissions are closed|queue is closed|operation was aborted due to timeout|GarlicSaves: .*(?:HTTP 429|HTTP 503|timeout)/i,
      title: t('GarlicSaves is overloaded'),
      steps: [t('Its free queue is full or closed: nothing is wrong with your PS5 or your PC.'), t('Retry later, or set a longer wait in Settings → Oracle. The GarlicSaves statistics can notify you when it takes jobs again.'), t('A Priority Queue subscription skips the free queue.')] },
    { code: 'GTE-GS-01', family: 'garlicsaves',
      match: /key oracle closed the connection without keys/i,
      title: t('The key oracle sent no keys'),
      steps: [t('Settings → Oracle: turn on “Use remote oracle” to use GarlicSaves.'), t('With a jailbroken PS5 as oracle: check that its oracle payload is running.')] },
    { code: 'GTE-GS-02', family: 'garlicsaves',
      match: /X-Worker-Key|HTTP 40[13]\b|Missing .*Key header|not authori[sz]ed|authorize this installation/i,
      title: t('GarlicSaves did not accept this installation'),
      steps: [t('Settings → Oracle → Authorize this installation again.')] },
    { code: 'GTE-GS-03', family: 'garlicsaves',
      match: /pairing keys did not arrive|No volunteer worker|HTOS returned|volunteer worker failed|GarlicSaves (?:job submission|job status|job result): (?:HTTP 5\d\d|timeout|network error)|stopped answering about this job/i,
      title: t('GarlicSaves could not do the job now'),
      steps: [t('Wait a few minutes and retry. The GarlicSaves statistics can notify you when it takes jobs again.')] },
    // Network
    { code: 'GTE-NET-04', family: 'network',
      match: /hardware-3 transfers need IPv6|IPv6 data listener|an IPv6 address is required|local PSK requires an IPv6/i,
      title: t('This PS5 needs IPv6 on the PC\'s network card'),
      steps: [t('Turn IPv6 on for the network card that reaches the PS5 (Console → Network status shows it), then retry.'), HELP_NETWORK] },
    { code: 'GTE-NET-05', family: 'network',
      match: /address already in use|WinError 10048|EADDRINUSE|Only one usage of each socket address/i,
      title: t('A port the app needs is already taken'),
      steps: [t('Close every other GarlicTransfer window or copy of the app, then retry.'), t('Still taken: restart the PC.')] },
    { code: 'GTE-NET-01', family: 'network',
      match: /no local IPv4 route to the selected PS5|discovery failed|No PS5 responded|Network is unreachable|WinError 10051|ENETUNREACH|EHOSTUNREACH|WinError 10065/i,
      title: t('This PC cannot reach the PS5'),
      steps: [t('Connect the PC and the PS5 to the same home router (no guest Wi-Fi, no VPN).'), HELP_NETWORK] },
    { code: 'GTE-NET-02', family: 'network',
      match: /refused|ECONNREFUSED|WinError 10061/i,
      title: t('The PS5 refused the connection'),
      steps: [t('On the PS5, go back to the home screen and close the game, then retry.'), HELP_NETWORK] },
    // PS5 side
    { code: 'GTE-PS5-08', family: 'ps5',
      match: /Uncheck Copy Console Settings/i,
      title: t('Upload stopped: “Copy Console Settings” was ticked on the PS5'),
      steps: [t('The app never sends console settings: they could damage the PS5 user or turn on parental controls. Nothing was changed.'),
        t('Leave “Copy Console Settings” unticked on the PS5: tick only the saves.')] },
    { code: 'GTE-PS5-01', family: 'ps5',
      match: /Selected console identity changed|power request console ID does not match|did not match the selected console/i,
      title: t('This is not the PS5 that was chosen or paired'),
      steps: [t('Console → Find PlayStations, choose the PS5 again, then pair it again if the app asks.')] },
    { code: 'GTE-PS5-02', family: 'ps5',
      match: /pairing timed out|Pairing stopped/i,
      title: t('Pairing did not finish'),
      steps: [t('Keep the PS5 on its home screen and enter the code shown by the app before it runs out.'), t('Then click Pair again.')] },
    { code: 'GTE-PS5-05', family: 'ps5',
      match: /save entries are not present on this console/i,
      title: t('These saves are no longer on the PS5'),
      steps: [t('Download → browse the PS5 again to see its saves as they are now.')] },
    { code: 'GTE-PS5-03', family: 'ps5',
      match: /(?:A0|metadata request|entry \d+ request|power request|DisconnectPS5) failed|failed with result 0x|rejected Data Transfer with result/i,
      title: t('The PS5 refused a Data Transfer request'),
      steps: [t('On the PS5, close the game and go back to the home screen, then retry.'), t('Refused again: restart the PS5.'), REPORT] },
    { code: 'GTE-PS5-04', family: 'ps5',
      match: /connection closed after \d+\/\d+ bytes|EOFError|Connection reset|WinError 10054|ECONNRESET|closed the connection/i,
      title: t('The PS5 closed the connection'),
      steps: [t('If the PS5 shows an error code, the app explains it in a window.'), t('Go back to the PS5 home screen, then retry.')] },
    { code: 'GTE-NET-03', family: 'network',
      match: /timed out|timeout|WinError 10060|ETIMEDOUT/i,
      title: t('The PS5 did not answer in time'),
      steps: [t('Keep the PS5 awake on its home screen (not in rest mode).'), t('A cable or a stronger Wi-Fi signal helps with large saves.'), HELP_NETWORK] },
    // Saves and library
    { code: 'GTE-SAVE-01', family: 'save',
      match: /unsupported encrypted save filename/i,
      title: t('A save file name the app cannot handle'),
      steps: [t('Download the other saves one by one.'), REPORT] },
    { code: 'GTE-SAVE-04', family: 'save',
      match: /save download (?:is incomplete|has no completion record)|missing or incomplete|changed during the download|completed save contains no files|payload is missing|Save file is missing|lacks (?:its|a) GFP5|redownload|has no files on disk|missing on disk/i,
      title: t('The downloaded save is incomplete'),
      steps: [t('Download this save again from the PS5.')] },
    { code: 'GTE-SAVE-05', family: 'save',
      match: /console manifest|account profile is missing|profile has no usable PSN|Account ID; download was not published|Browse (?:that|the source) PS5/i,
      title: t('Information about the PS5 or its users is missing'),
      steps: [t('Download → browse that PS5 again so the app reads its users.')] },
    { code: 'GTE-SAVE-06', family: 'save',
      match: /duplicate (?:save )?filenames|conflicting library ID|multiple (?:save|account\/game) identit|does not match its game ID|identity does not match/i,
      title: t('The save files do not belong together'),
      steps: [t('Download the save again instead of mixing files from several saves.')] },
    { code: 'GTE-LIB-03', family: 'library',
      match: /symbolic link|cannot be linked|special paths|not a normal folder|case-conflicting|outside its|path is too long/i,
      title: t('The library folder holds links or unusual files'),
      steps: [t('Use a plain folder for the library, not a synced, linked or network folder.'), t('Or choose another library folder in Settings.')] },
    { code: 'GTE-SAVE-02', family: 'save',
      match: /Metadata missing or empty|Invalid transfer metadata|metadata\.db/i,
      title: t('The list of saves of this PS5 is missing or damaged'),
      steps: [t('Download → browse the PS5 again: the list is read again.')] },
    { code: 'GTE-SAVE-03', family: 'save',
      match: /accountId|account ID (?:is|must)|Account ID (?:is|must)|unsigned decimal PSN/i,
      title: t('The Account ID is not valid'),
      steps: [t('Type the 16 hexadecimal digits of the Account ID, or the decimal PSN ID, in Settings → Saved accounts.')] },
    { code: 'GTE-LIB-02', family: 'library',
      match: /No space left|ENOSPC|WinError 112|disk is full/i,
      title: t('The disk is full'),
      steps: [t('Free some space, or choose a library folder on another drive in Settings.')] },
    { code: 'GTE-LIB-01', family: 'library',
      match: /download session folder is unavailable|library folder|EACCES|EPERM|Permission denied|WinError 5\b|read-only file system|EROFS/i,
      title: t('The save folder cannot be used'),
      steps: [t('Check that the drive of the library is plugged in and writable.'), t('Or choose another library folder in Settings.')] },
    // Python and the app itself
    { code: 'GTE-APP-02', family: 'app',
      match: /No module named|ModuleNotFoundError|python3?: not found|Python was not found/i,
      title: t('Python is not ready for transfers'),
      steps: [t('Windows and macOS: reinstall the app. Linux: install the command the app gave at start-up.')] },
    { code: 'GTE-APP-01', family: 'app',
      match: /must (?:be|contain)|unexpected|invalid|mismatch|malformed|exceeds|too large|did not complete|empty (?:body|plaintext)/i,
      title: t('Unexpected answer from the PS5, or a bug in the app'),
      steps: [t('Retry once from the PS5 home screen.'), REPORT] },
  ];

  // Function = Classify
  // The catalogue entry for a message, or null.
  function classify(message) {
    const text = String(message || '');
    if (!text) return null;
    for (const rule of RULES) {
      if (rule.match.test(text)) return { code: rule.code, family: rule.family, title: rule.title, steps: rule.steps.slice() };
    }
    return null;
  }

  // Function = Line
  // One log line: "Title. What to do: step 1 step 2", translated.
  function line(entry, translate = value => value) {
    if (!entry) return '';
    return `${translate(entry.title)}. ${translate('What to do:')} ${entry.steps.map(step => translate(step)).join(' ')}`;
  }

  t('What to do:');
  return { classify, line, RULES };
});
