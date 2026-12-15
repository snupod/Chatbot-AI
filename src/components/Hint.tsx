import * as Tooltip from '@radix-ui/react-tooltip';
import type { ReactNode } from 'react';

/**
 * Hint — hover card ala shadcn/ui (Tooltip Radix) dengan gaya tema aplikasi.
 * Dipakai untuk ikon-ikon rail; matikan (enabled=false) saat sidebar terbuka
 * agar tooltip tidak muncul dobel dengan label yang sudah terlihat.
 */
export function Hint({
  label,
  children,
  enabled = true,
  side = 'right',
}: {
  label: ReactNode;
  children: ReactNode;
  enabled?: boolean;
  side?: 'top' | 'right' | 'bottom' | 'left';
}) {
  if (!enabled) return <>{children}</>;
  return (
    <Tooltip.Root>
      <Tooltip.Trigger asChild>{children}</Tooltip.Trigger>
      <Tooltip.Portal>
        <Tooltip.Content
          side={side}
          sideOffset={10}
          className="hint-content"
          collisionPadding={8}
        >
          {label}
        </Tooltip.Content>
      </Tooltip.Portal>
    </Tooltip.Root>
  );
}
