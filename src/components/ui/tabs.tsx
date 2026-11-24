import * as React from "react";
import { Tabs as TabsPrimitive } from "radix-ui";
import { cn } from "@/lib/utils";

/**
 * shadcn/ui Tabs drawn as an Apple segmented control. Radix keeps the tab
 * semantics and arrow-key roving; the list paints one raised thumb that slides
 * between equal-width segments on the critically damped spring, instead of each
 * trigger swapping its own background.
 */
function Tabs({ className, ...props }: React.ComponentProps<typeof TabsPrimitive.Root>) {
  return <TabsPrimitive.Root data-slot="tabs" className={cn("flex flex-col", className)} {...props} />;
}

type SegmentProps = {
  /** Index of the active trigger: where the thumb sits. */
  segment: number;
  /** Number of triggers; every segment gets an equal share of the width. */
  segments: number;
};

function TabsList({
  className,
  style,
  segment,
  segments,
  ...props
}: React.ComponentProps<typeof TabsPrimitive.List> & SegmentProps) {
  return (
    <TabsPrimitive.List
      data-slot="tabs-list"
      className={cn(
        "relative inline-grid h-8 auto-cols-fr pointer-coarse:h-12 grid-flow-col rounded-[10px] bg-fill p-0.5",
        "before:absolute before:inset-y-0.5 before:left-0.5 before:w-[calc((100%-0.25rem)/var(--segments))] before:translate-x-[calc(var(--segment)*100%)] before:rounded-lg before:bg-surface-raised before:shadow-raised before:transition-[translate] before:duration-440 before:ease-spring",
        className,
      )}
      style={{ "--segment": segment, "--segments": segments, ...style } as React.CSSProperties}
      {...props}
    />
  );
}

function TabsTrigger({ className, ...props }: React.ComponentProps<typeof TabsPrimitive.Trigger>) {
  return (
    <TabsPrimitive.Trigger
      data-slot="tabs-trigger"
      className={cn(
        "relative inline-flex h-full cursor-pointer items-center justify-center gap-1.5 rounded-lg px-3 text-[13px] font-medium whitespace-nowrap text-ink select-none disabled:pointer-events-none disabled:opacity-50 data-[state=active]:font-semibold [&_svg]:size-4 [&_svg]:shrink-0",
        className,
      )}
      {...props}
    />
  );
}

function TabsContent({ className, ...props }: React.ComponentProps<typeof TabsPrimitive.Content>) {
  return <TabsPrimitive.Content data-slot="tabs-content" className={cn("outline-none", className)} {...props} />;
}

export { Tabs, TabsList, TabsTrigger, TabsContent };
