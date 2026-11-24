import * as React from "react";
import { Switch as SwitchPrimitive } from "radix-ui";
import { cn } from "@/lib/utils";

/**
 * shadcn/ui Switch with iOS proportions: a white thumb in both schemes that
 * travels on the critically damped spring, over a primary (on) or neutral (off) track.
 * Like iOS, the thumb stretches while pressed (20px -> 24px), toward the side it
 * would travel to, so the press answers before the release.
 */
function Switch({ className, ...props }: React.ComponentProps<typeof SwitchPrimitive.Root>) {
  return (
    <SwitchPrimitive.Root
      data-slot="switch"
      className={cn(
        "peer group/switch inline-flex h-6 w-10 shrink-0 cursor-pointer items-center rounded-full p-0.5 transition-colors duration-200 disabled:cursor-not-allowed disabled:opacity-50 data-[state=checked]:bg-primary data-[state=unchecked]:bg-fill-strong",
        className,
      )}
      {...props}
    >
      <SwitchPrimitive.Thumb
        data-slot="switch-thumb"
        className="pointer-events-none block size-5 rounded-full bg-white shadow-raised transition-[translate,width] duration-440 ease-spring group-active/switch:w-6 data-[state=checked]:translate-x-4 group-active/switch:data-[state=checked]:translate-x-3"
      />
    </SwitchPrimitive.Root>
  );
}

export { Switch };
