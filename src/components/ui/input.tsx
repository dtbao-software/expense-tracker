import * as React from "react";
import { cn } from "@/lib/utils";

/**
 * shadcn/ui Input as a filled field: no hairline, the global focus ring marks
 * the active field, the way macOS draws focus around a text field.
 */
function Input({ className, type, ...props }: React.ComponentProps<"input">) {
  return (
    <input
      type={type}
      data-slot="input"
      className={cn(
        "h-9 w-full min-w-0 rounded-xl bg-surface-2 px-3 text-sm text-ink transition-colors duration-200 placeholder:text-ink-muted disabled:cursor-not-allowed disabled:opacity-50",
        className,
      )}
      {...props}
    />
  );
}

export { Input };
