// GarlicTransfer Enhanced 0.5.1: the GarlicSaves free queue suspended.
//
// On 12/12/2026 GarlicSaves suspended its free queue until further notice;
// the Priority Queue keeps working. A transfer used to wait up to 30 minutes
// for a free queue that is closed (Settings → Oracle), sending a job every
// 30 seconds for nothing. Now:
//   - a GarlicSaves answer that says the free queue is suspended stops the
//     wait at once;
//   - before a transfer opens the PS5 session, the public statistics are read:
//     a closed free queue with no job in it is a suspension, not a full queue.
//     A Priority Queue member is never stopped.
// Nothing here sends a free job: the app only stops asking.

const SUSPENDED = 'GarlicSaves has suspended its free queue until further notice. '
  + 'Transfers need a Priority Queue subscription or a jailbroken PS5 as local oracle.';

// Words GarlicSaves (or a proxy in front of it) uses for a suspension, as
// opposed to a full or busy queue.
const SUSPENDED_WORDS = /\bsuspend(?:ed|s)?\b|until further notice|free (?:queue|tier|jobs|submissions)[^.]{0,40}\b(?:paused|disabled|unavailable|not available|stopped)\b|(?:priority|supporters?|paid|subscribers?)(?: members)? only|only (?:for )?(?:priority|supporters?|paid|subscribers?)/i;

// Function = Suspended Message
function suspendedMessage(text) {
  return SUSPENDED_WORDS.test(String(text || ''));
}

// Function = Suspended From Stats
// A queue GarlicSaves closes because it is full still has jobs in it; a
// suspended one is closed and empty.
function suspendedFromStats(status) {
  if (!status || typeof status !== 'object') return false;
  return status.freeQueueClosed === true && status.freeQueued === 0;
}

// Function = Priority Active
function priorityActive(account) {
  return account?.state === 'ok' && account.membership?.state === 'active';
}

// Function = Free Queue Gate
// check() → { suspended, reason }. Any reading problem lets the transfer go
// on as before: the gate never blocks on a guess.
function createFreeQueueGate({ readStats, readPriority, timeoutMs = 4000 }) {
  const within = promise => Promise.race([
    Promise.resolve().then(promise).catch(() => null),
    new Promise(resolve => setTimeout(() => resolve(null), timeoutMs)),
  ]);
  async function check() {
    const stats = await within(readStats);
    if (!suspendedFromStats(stats)) return { suspended: false, reason: '' };
    const account = await within(readPriority);
    if (priorityActive(account)) return { suspended: false, reason: 'priority' };
    return { suspended: true, reason: 'stats' };
  }
  return { check };
}

module.exports = { SUSPENDED, suspendedMessage, suspendedFromStats, priorityActive, createFreeQueueGate };
