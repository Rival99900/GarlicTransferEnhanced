const net = require('node:net');
const { fetchRemote } = require('./proxy.cjs');
const { createQueueEstimate, queueLine } = require('./enhanced/queue_eta.cjs');
const { SUSPENDED, suspendedMessage, DAILY_LIMIT, dailyLimitMessage } = require('./enhanced/free_queue.cjs');

function apiBase(serverUrl) {
  return serverUrl.replace(/\/+$/, '');
}

// Statuses that mean "try again": rate limit, server or gateway trouble.
const TRANSIENT_STATUS = new Set([429, 500, 502, 503, 504]);
// A gateway status means the request did not reach the job server, so even
// the job submission can be repeated without creating a second job.
const GATEWAY_STATUS = new Set([429, 502, 503, 504]);
const REQUEST_TIMEOUT_MS = 30000;
// GarlicTransfer Enhanced 0.5.0: a busy free queue needs more than 10 minutes
// (about 4 s a position), so the whole wait defaults to 30 minutes and is a
// setting (Settings → Oracle). The Python side waits as long.
const JOB_DEADLINE_MS = 1800000;
// The job submission can be slow while GarlicSaves is overloaded.
const SUBMIT_TIMEOUT_MS = 60000;
// Pause between submissions while GarlicSaves keeps its free queue closed.
const CLOSED_QUEUE_PAUSE_MS = 30000;
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));

// Function = Request Never Sent
// True for connection failures that happen before any byte reaches the
// server (Node fetch codes and Chromium net errors), so a POST is safe to repeat.
function neverSent(error) {
  const code = error?.cause?.code || error?.code || '';
  if (['ECONNREFUSED', 'ENOTFOUND', 'EAI_AGAIN', 'ENETUNREACH', 'EHOSTUNREACH'].includes(code)) return true;
  return /ERR_(?:CONNECTION_REFUSED|NAME_NOT_RESOLVED|NAME_RESOLUTION_FAILED|ADDRESS_UNREACHABLE|INTERNET_DISCONNECTED)/
    .test(String(error?.message || ''));
}

// Function = Short HTML Description
// HTML error pages (proxies, Cloudflare) are reduced to their title.
function describeBody(text) {
  const title = /<title[^>]*>([^<]{1,120})<\/title>/i.exec(text)?.[1]?.replace(/\s+/g, ' ').trim();
  if (title) return title;
  return text.replace(/<[^>]*>/g, ' ').replace(/\s+/g, ' ').trim().slice(0, 200);
}

async function responseJson(response) {
  const text = await response.text();
  try {
    return JSON.parse(text);
  } catch {
    const error = new Error(`HTOS returned a non-JSON response (${response.status}): ${describeBody(text)}`);
    error.status = response.status;
    throw error;
  }
}

// Function = Request With Retries
// Returns { response, data }. The statuses in `retryOn` and the network
// errors accepted by `retryNetworkError` are retried with a growing delay;
// other answers are returned.
async function requestJson(url, options, proxyUrl, { attempts = 1, retryOn = TRANSIENT_STATUS, onLog = () => {},
  retryNetworkError = () => true, isCancelled = () => false, label = 'request', baseDelayMs = 1000,
  fetchTimeoutMs = REQUEST_TIMEOUT_MS } = {}) {
  for (let attempt = 1; ; attempt++) {
    if (isCancelled()) throw new Error('The Data Transfer connection closed');
    let response = null;
    let data;
    let failure = null;
    try {
      response = await fetchRemote(url, { ...options, signal: AbortSignal.timeout(fetchTimeoutMs) }, proxyUrl);
      data = await responseJson(response);
    } catch (error) {
      failure = error;
    }
    const status = response?.status;
    // A suspended free queue is not a passing error: no quick retries.
    const retryable = failure
      ? (status === undefined ? retryNetworkError(failure) : retryOn.has(status))
      : retryOn.has(status) && !suspendedMessage(data?.error) && !dailyLimitMessage(data?.error);
    if (!retryable || attempt >= attempts) {
      if (failure) throw failure;
      return { response, data };
    }
    const delay = Math.min(baseDelayMs * 2 ** (attempt - 1), 15000);
    const reason = status ? `HTTP ${status}` : (failure?.name === 'TimeoutError' ? 'timeout' : 'network error');
    onLog(`[oracle] GarlicSaves ${label}: ${reason}, retrying in ${Math.round(delay / 1000)} s (${attempt}/${attempts - 1})`);
    await sleep(delay);
  }
}

async function submitDerivation(serverUrl, workerKey, clientValue, serverValue, proxyUrl, retry = {}) {
  const form = new FormData();
  form.append('operation', 'ppr_derive');
  form.append('client_value', clientValue);
  form.append('server_value', serverValue);
  // A timeout can hide a job the server did create: the same key lets
  // GarlicSaves drop the copy if it supports it (other servers ignore it).
  const headers = { 'X-Worker-Key': workerKey };
  if (retry.requestId) headers['Idempotency-Key'] = retry.requestId;
  const { response, data } = await requestJson(`${apiBase(serverUrl)}/api/v1/jobs`, {
    method: 'POST',
    headers,
    body: form,
  }, proxyUrl, { attempts: 3, retryOn: GATEWAY_STATUS, fetchTimeoutMs: SUBMIT_TIMEOUT_MS,
    retryNetworkError: error => neverSent(error) || error?.name === 'TimeoutError',
    label: 'job submission', ...retry });
  if (!response.ok) {
    const error = new Error(data.error || `HTOS rejected the derivation (${response.status})`);
    error.status = response.status;
    error.retryAfter = Number(response.headers?.get?.('retry-after')) || 0;
    throw error;
  }
  if (!data.job_id) throw new Error('HTOS did not return a job ID');
  return { jobId: data.job_id, jobToken: data.job_token || '' };
}

// Function = Queue Closed
// True when GarlicSaves refuses a job only because it is busy (429 rate
// limit, closed free queue, 503): the job can be sent again later.
function queueClosed(error) {
  return [429, 503].includes(error?.status) || /queue|closed|busy|too many/i.test(String(error?.message || ''));
}

// Function = Submit When Open
// Keeps the PS5 session alive while GarlicSaves keeps its free queue closed,
// and sends the job again until the wait deadline.
async function submitWhenOpen(serverUrl, workerKey, clientValue, serverValue, proxyUrl, retry = {}) {
  const { deadline = Date.now() + JOB_DEADLINE_MS, onLog = () => {}, isCancelled = () => false,
    pauseMs = CLOSED_QUEUE_PAUSE_MS } = retry;
  const requestId = retry.requestId || require('node:crypto').randomUUID();
  for (;;) {
    if (isCancelled()) throw new Error('The Data Transfer connection closed');
    try {
      return await submitDerivation(serverUrl, workerKey, clientValue, serverValue, proxyUrl, { ...retry, requestId });
    } catch (error) {
      const left = deadline - Date.now();
      // The free jobs of the day are used: nothing opens again before tomorrow.
      if (dailyLimitMessage(error?.message)) {
        throw Object.assign(new Error(DAILY_LIMIT), { code: 'FREE_DAILY_LIMIT', detail: error.message });
      }
      if (!queueClosed(error) && error?.name !== 'TimeoutError') throw error;
      // GarlicTransfer Enhanced 0.5.1: a suspended free queue does not open
      // again in a few minutes; stop at once instead of asking every 30 s.
      if (suspendedMessage(error.message) || (retry.freeQueueSuspended && await retry.freeQueueSuspended())) {
        throw Object.assign(new Error(SUSPENDED), { code: 'FREE_QUEUE_SUSPENDED', detail: error.message });
      }
      const pause = error.retryAfter ? Math.min(Math.max(error.retryAfter * 1000, 5000), 120000) : pauseMs;
      if (left <= pause) {
        throw new Error(`GarlicSaves did not take the job within ${Math.round((retry.deadlineMs || JOB_DEADLINE_MS) / 60000)} minutes `
          + `(${error.message}). Try again later, or set a longer wait in Settings → Oracle.`);
      }
      onLog(`[oracle] GarlicSaves is not taking free jobs right now (${error.message}). `
        + `Trying again in ${Math.round(pause / 1000)} s; about ${Math.ceil(left / 60000)} min left to wait.`);
      await sleep(pause);
    }
  }
}

async function derivationResult(serverUrl, workerKey, jobId, jobToken, onLog, proxyUrl, retry = {}) {
  const { deadlineMs = JOB_DEADLINE_MS, pollMs = 1000, isCancelled = () => false } = retry;
  const deadline = retry.deadline || Date.now() + deadlineMs;
  const headers = { 'X-Worker-Key': workerKey, 'X-Job-Token': jobToken };
  let logCount = 0;
  let queuePosition = 0;
  const queueEstimate = createQueueEstimate();
  let done = false;
  // GarlicTransfer Enhanced 0.5.6: a job that waits without news still says
  // so every 30 s, so a long wait never looks like a frozen pairing.
  let lastNote = Date.now();
  while (Date.now() < deadline) {
    const { response, data } = await requestJson(`${apiBase(serverUrl)}/api/v1/jobs/${jobId}`, { headers }, proxyUrl,
      { attempts: 5, label: 'job status', onLog, ...retry });
    if (!response.ok) throw new Error(data.error || 'Could not read the derivation job');
    const jobLogs = data.logs || [];
    if (jobLogs.length > logCount) lastNote = Date.now();
    for (const entry of jobLogs.slice(logCount)) {
      if (entry.msg) onLog(`[worker] ${entry.msg}`);
    }
    logCount = jobLogs.length;
    if (data.status === 'queued' && data.queue_position > 0 && data.queue_position !== queuePosition) {
      queuePosition = data.queue_position;
      lastNote = Date.now();
      onLog(queueLine(queuePosition, data.queue_total, queueEstimate.update(queuePosition)));
    }
    if (!['done', 'failed'].includes(data.status) && Date.now() - lastNote >= (retry.noteMs || 30000)) {
      lastNote = Date.now();
      onLog(`[oracle] still waiting for GarlicSaves (${data.status || 'unknown'})`);
    }
    if (data.status === 'done') {
      done = true;
      break;
    }
    if (data.status === 'failed') throw new Error(data.error || 'The volunteer worker failed');
    if (isCancelled()) throw new Error('The Data Transfer connection closed');
    await sleep(pollMs);
  }
  if (!done) {
    throw new Error(`No volunteer worker finished the derivation within ${Math.round(deadlineMs / 60000)} minutes; try again later`);
  }
  const { response, data } = await requestJson(`${apiBase(serverUrl)}/api/v1/jobs/${jobId}/result`, { headers }, proxyUrl,
    { attempts: 3, label: 'job result', onLog, ...retry });
  if (!response.ok) throw new Error(data.error || 'Could not download the derivation result');
  for (const name of ['key1', 'key2', 'nonce1', 'nonce2']) {
    if (typeof data[name] !== 'string') throw new Error(`Worker result is missing ${name}`);
    const expected = name.startsWith('key') ? 32 : 8;
    if (data[name].length !== expected || !/^[0-9a-f]+$/i.test(data[name])) {
      throw new Error(`Worker returned an invalid ${name}`);
    }
  }
  return Buffer.concat([
    Buffer.from(data.key1, 'hex'),
    Buffer.from(data.key2, 'hex'),
    Buffer.from(data.nonce1, 'hex'),
    Buffer.from(data.nonce2, 'hex'),
  ]);
}

async function startRemoteOracle({ serverUrl, workerKey, proxyUrl, onLog, onFailure = () => {}, retry = {}, waitMs = JOB_DEADLINE_MS }) {
  const sockets = new Set();
  const relay = { lastError: '' };
  const server = net.createServer({ allowHalfOpen: true }, (socket) => {
    sockets.add(socket);
    let input = Buffer.alloc(0);
    let running = false;
    let closed = false;
    // Stop polling GarlicSaves once this connection is reset or the relay is
    // stopped. A half-close is not a cancellation: the backend may shut down
    // its sending side while it waits for the keys.
    const jobRetry = { deadlineMs: waitMs, ...retry, onLog, isCancelled: () => closed };
    socket.on('data', (chunk) => {
      if (running) return;
      input = Buffer.concat([input, chunk]);
      if (input.length < 32) return;
      running = true;
      const clientValue = input.subarray(0, 16).toString('hex');
      const serverValue = input.subarray(16, 32).toString('hex');
      jobRetry.deadline = Date.now() + jobRetry.deadlineMs;
      relay.lastError = '';
      (async () => {
        const { jobId, jobToken } = await submitWhenOpen(serverUrl, workerKey, clientValue, serverValue, proxyUrl, jobRetry);
        onLog(`[oracle] submitted PPR job ${jobId}`);
        const result = await derivationResult(serverUrl, workerKey, jobId, jobToken, onLog, proxyUrl, jobRetry);
        if (!closed) socket.end(result);
      })().catch((error) => {
        relay.lastError = error.message;
        if (!closed) {
          onLog(`[oracle] ${error.message}`);
          // GarlicSaves' own words, so a wrong reading of them shows in the log (#112).
          if (error.detail && error.detail !== error.message) onLog(`[oracle] GarlicSaves said: ${String(error.detail).slice(0, 300)}`);
          onFailure(error);
        }
        socket.destroy();
      });
    });
    socket.on('close', () => {
      closed = true;
      sockets.delete(socket);
    });
    socket.on('error', () => {
      closed = true;
      sockets.delete(socket);
    });
  });
  await new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(0, '127.0.0.1', resolve);
  });
  return Object.assign(relay, { server, sockets, port: server.address().port });
}

function stopRemoteOracle(relay) {
  if (!relay) return;
  for (const socket of relay.sockets) socket.destroy();
  relay.server.close();
}

module.exports = { startRemoteOracle, stopRemoteOracle, neverSent, queueClosed, JOB_DEADLINE_MS };
