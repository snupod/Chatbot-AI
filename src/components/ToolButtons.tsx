import { TOOLS, TOOL_LIST } from '../lib/tools.js';
import { useWorkspaceStore } from '../store/workspace-store.js';
import { Hint } from './Hint.js';

export function ToolIconSvg({ svg, size = 18 }: { svg: string; size?: number }) {
  return (
    <span
      style={{ width: size, height: size, display: 'inline-flex' }}
      dangerouslySetInnerHTML={{
        __html: svg.replace(
          /<svg /,
          `<svg width="${size}" height="${size}" `,
        ),
      }}
    />
  );
}

// Ikon baris menu (gaya garis, konsisten dengan ikon "Chat baru").
const ROW_ICONS: Record<string, string> = {
  documents:
    '<path d="M8 2h8a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2z"/><line x1="9.5" y1="8" x2="14.5" y2="8"/><line x1="9.5" y1="12" x2="14.5" y2="12"/><line x1="9.5" y1="16" x2="12.5" y2="16"/>',
  medical:
    '<path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/><line x1="12" y1="8.5" x2="12" y2="14.5"/><line x1="9" y1="11.5" x2="15" y2="11.5"/>',
};

function RowIcon({ id }: { id: string }) {
  return (
    <svg
      className="tool-row-icon"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.6}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
      dangerouslySetInnerHTML={{ __html: ROW_ICONS[id] ?? '' }}
    />
  );
}

export function ToolButtons({ rail = false }: { rail?: boolean }) {
  const tool = useWorkspaceStore((s) => s.tool);
  const setTool = useWorkspaceStore((s) => s.setTool);

  return (
    <>
      {TOOL_LIST.map((id) => {
        const t = TOOLS[id];
        return (
          <Hint key={id} label={t.name} enabled={rail}>
            <button
              className={`tool${tool === id ? ' selected' : ''}`}
              title={rail ? undefined : `${t.name} — ${t.subtitle}`}
              onClick={() => setTool(id)}
            >
              <RowIcon id={id} />
              <span className="tool-name">{t.name}</span>
            </button>
          </Hint>
        );
      })}
    </>
  );
}
