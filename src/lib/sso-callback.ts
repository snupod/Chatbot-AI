/** Callback destinations are local routes; never re-enter the callback itself. */
export function safeReturnPath(value: string | null): string {
  if (!value?.startsWith('/') || value.startsWith('//')) return '/';
  try {
    const target = new URL(value, 'https://callback.invalid');
    if (target.origin !== 'https://callback.invalid' || /^\/callback(?:\/|$)/.test(target.pathname)) return '/';
    return `${target.pathname}${target.search}${target.hash}`;
  } catch { return '/'; }
}

interface CallbackEffects {
  removeToken: () => void;
  exchange: (token: string) => Promise<void>;
  loadSessions: () => Promise<void>;
  refreshUsage: () => Promise<void>;
  navigate: (path: string) => void;
  fail: () => void;
}

export async function completeSsoCallback(params: URLSearchParams, effects: CallbackEffects): Promise<void> {
  const token = params.get('token');
  const returnPath = safeReturnPath(params.get('return'));
  effects.removeToken();
  if (!token || !/^[a-f\d]{48}$/i.test(token)) {
    effects.fail();
    return;
  }
  try {
    await effects.exchange(token);
    await Promise.all([effects.loadSessions(), effects.refreshUsage()]);
    effects.navigate(returnPath);
  } catch {
    // Recovery must be a deliberate user action, never another automatic login redirect.
    effects.fail();
  }
}
