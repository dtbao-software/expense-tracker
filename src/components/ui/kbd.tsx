import * as React from "react";
import { cn } from "@/lib/utils";

/**
 * shadcn/ui Kbd as a small keycap: hairline edge plus a 1px bottom lip on the
 * surface colour, so the muted label keeps >= 4.5:1 in both schemes.
 */
function Kbd({ className, ...props }: React.ComponentProps<"kbd">) {
  return (
    <kbd
      data-slot="kbd"
      className={cn(
        "pointer-events-none inline-flex h-5 min-w-5 items-center justify-center rounded-[5px] border border-line bg-surface px-1 font-sans text-xs leading-none font-medium text-ink-muted shadow-[0_1px_0_var(--border)] select-none",
        className,
      )}
      {...props}
    />
  );
}

function KbdGroup({ className, ...props }: React.ComponentProps<"kbd">) {
  return <kbd data-slot="kbd-group" className={cn("inline-flex items-center gap-1", className)} {...props} />;
}

export { Kbd, KbdGroup };
