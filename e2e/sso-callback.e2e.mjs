import { before, after, it } from 'node:test';
import assert from 'node:assert/strict';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';

let server;
let completeSsoCallback;
let safeReturnPath;
before(async () => {
  server = await createServer({
    root: fileURLToPath(new URL('../', import.meta.url)),
    configFile: false,
    server: { middlewareMode: true, hmr: false, watch: null },
    appType: 'custom',
    optimizeDeps: { noDiscovery: true },
  });
  ({ completeSsoCallback, safeReturnPath } = await server.ssrLoadModule('/src/lib/sso-callback.ts'));
});
after(async () => { await server?.close(); });

function effects({ reject = false } = {}) {
  const calls = [];
  return { calls,
    removeToken: () => calls.push('remove-token'),
    exchange: async () => { calls.push('exchange'); if (reject) throw Error('invalid token'); },
    loadSessions: async () => { calls.push('sessions'); },
    refreshUsage: async () => { calls.push('usage'); },
    navigate: path => calls.push(`navigate:${path}`),
    fail: () => calls.push('error'),
  };
}

it('missing or malformed tokens never reach exchange or restart login', async () => {
  for (const value of [null, '', 'undefined', 'null', 'short', 'x'.repeat(48)]) {
    const params = new URLSearchParams();
    if (value !== null) params.set('token', value);
    const flow = effects();
    await completeSsoCallback(params, flow);
    assert.deepEqual(flow.calls, ['remove-token', 'error']);
  }
});

it('cleans the URL before exchange and opens workspace only after successful exchange', async () => {
  const flow = effects();
  await completeSsoCallback(new URLSearchParams({ token: 'a'.repeat(48), return: '/?tool=medical' }), flow);
  assert.deepEqual(flow.calls, ['remove-token', 'exchange', 'sessions', 'usage', 'navigate:/?tool=medical']);
});

it('a rejected exchange stops on an error without fallback authentication or redirect', async () => {
  const flow = effects({ reject: true });
  await completeSsoCallback(new URLSearchParams({ token: 'a'.repeat(48) }), flow);
  assert.deepEqual(flow.calls, ['remove-token', 'exchange', 'error']);
});

it('return paths cannot leave the app or re-enter callback', () => {
  for (const value of [null, 'https://outside.invalid', '//outside.invalid', '/\\outside.invalid', '/callback', '/callback?token=undefined', '/callback/']) {
    assert.equal(safeReturnPath(value), '/');
  }
  assert.equal(safeReturnPath('/upgrade?plan=pro'), '/upgrade?plan=pro');
});
