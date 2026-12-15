import { useToastStore } from '../lib/toast.js';

export function Toasts() {
  const items = useToastStore((s) => s.items);
  const remove = useToastStore((s) => s.remove);
  if (items.length === 0) return null;
  return (
    <div className="toast-wrap">
      {items.map((t) => (
        <div
          key={t.id}
          className={`toast${t.kind === 'error' ? ' error' : ''}`}
          onClick={() => remove(t.id)}
          role="status"
        >
          {t.text}
        </div>
      ))}
    </div>
  );
}
