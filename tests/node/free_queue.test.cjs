// GarlicTransfer Enhanced 0.5.1: telling a suspended GarlicSaves free queue
// from a full one (electron/enhanced/free_queue.cjs).
const test = require('node:test');
const assert = require('node:assert/strict');
const { suspendedMessage, suspendedFromStats, createFreeQueueGate, SUSPENDED } = require('../../electron/enhanced/free_queue.cjs');

test('a suspension message is told apart from a full or busy queue', () => {
  for (const text of [
    'The free queue is suspended until further notice.',
    'Free queue suspended',
    'GarlicSaves returned HTTP 403: free jobs are paused for now',
    'Free submissions are disabled at this time.',
    'Priority members only',
    'This queue is only for supporters.',
  ]) assert.equal(suspendedMessage(text), true, text);
  for (const text of [
    'Free submissions are closed until volunteer workers clear the queue. Current free queue: 29.',
    'HTTP 429: Too many requests',
    'HTTP 503: Service Unavailable',
    'The operation was aborted due to timeout',
    '',
    undefined,
  ]) assert.equal(suspendedMessage(text), false, String(text));
});

test('only a closed and empty free queue counts as suspended', () => {
  assert.equal(suspendedFromStats({ freeQueueClosed: true, freeQueued: 0 }), true);
  assert.equal(suspendedFromStats({ freeQueueClosed: true, freeQueued: 480 }), false);
  assert.equal(suspendedFromStats({ freeQueueClosed: false, freeQueued: 0 }), false);
  assert.equal(suspendedFromStats({ freeQueueClosed: null, freeQueued: null }), false);
  assert.equal(suspendedFromStats(null), false);
});

test('the gate never stops a Priority Queue member, and lets everything else go on a reading problem', async () => {
  const closed = async () => ({ freeQueueClosed: true, freeQueued: 0 });
  const member = async () => ({ state: 'ok', membership: { state: 'active' } });
  const free = async () => ({ state: 'ok', membership: { state: 'none' } });
  assert.deepEqual(await createFreeQueueGate({ readStats: closed, readPriority: free }).check(), { suspended: true, reason: 'stats' });
  assert.equal((await createFreeQueueGate({ readStats: closed, readPriority: member }).check()).suspended, false);
  assert.equal((await createFreeQueueGate({ readStats: async () => { throw new Error('offline'); }, readPriority: free }).check()).suspended, false);
  assert.equal((await createFreeQueueGate({ readStats: () => new Promise(() => {}), readPriority: free, timeoutMs: 20 }).check()).suspended, false);
  assert.equal((await createFreeQueueGate({ readStats: closed, readPriority: async () => ({ state: 'unavailable' }) }).check()).suspended, true);
  assert.match(SUSPENDED, /Priority Queue subscription or a jailbroken PS5/);
});
