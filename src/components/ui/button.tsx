import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { Slot } from "radix-ui";
import { cn } from "@/lib/utils";

/**
 * shadcn/ui Button on the app's tokens. Apple-style: filled rather than outlined,
 * the press lands on pointer-down (`press` utility in index.css), and focus uses
 * the global `:focus-visible` ring instead of drawing a second one. On a touch
 * screen (coarse pointer) every size grows to Apple's 44px minimum target; a
 * mouse keeps the dense desktop sizes.
 */
const buttonVariants = cva(
  "press inline-flex shrink-0 cursor-pointer pointer-coarse:min-h-11 items-center justify-center gap-1.5 rounded-xl text-sm font-medium whitespace-nowrap select-none disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
  {
    variants: {
      variant: {
        // Disabled for a missing input, a filled button turns grey like the other
        // variants: a faded blue still read as pressable. Disabled because it is
        // busy (aria-busy, e.g. "Đang lưu…"), it keeps its colour, so saving does
        // not flash grey on every Enter.
        default:
          "bg-primary font-semibold text-on-primary hover:bg-primary/90 [&:disabled:not([aria-busy=true])]:bg-fill [&:disabled:not([aria-busy=true])]:text-ink",
        secondary: "bg-fill text-ink hover:bg-fill-strong",
        ghost: "text-ink hover:bg-fill",
        destructive: "text-danger hover:bg-danger/10",
      },
      size: {
        default: "h-9 px-4",
        xs: "h-7 rounded-lg px-2.5 text-xs",
        sm: "h-8 rounded-lg px-3",
        lg: "h-11 px-5 text-[15px]",
        icon: "size-9 pointer-coarse:min-w-11",
        "icon-sm": "size-8 rounded-lg pointer-coarse:min-w-11",
      },
    },
    defaultVariants: {
      variant: "default",
      size: "default",
    },
  },
);

function Button({
  className,
  variant = "default",
  size = "default",
  asChild = false,
  type = "button",
  ...props
}: React.ComponentProps<"button"> &
  VariantProps<typeof buttonVariants> & {
    asChild?: boolean;
  }) {
  const Comp = asChild ? Slot.Root : "button";

  return (
    <Comp
      data-slot="button"
      data-variant={variant}
      data-size={size}
      type={asChild ? undefined : type}
      className={cn(buttonVariants({ variant, size, className }))}
      {...props}
    />
  );
}

export { Button, buttonVariants };
