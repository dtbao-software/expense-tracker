import * as React from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

/**
 * shadcn/ui Alert as a tinted inline banner. The text stays in the ink colour and
 * the meaning is carried by the icon and tint, so the message keeps full contrast
 * and never relies on colour alone. `destructive` announces itself as an alert;
 * `success` as a polite status.
 */
const alertVariants = cva(
  "flex w-full items-start gap-2.5 rounded-xl px-3.5 py-2.5 text-sm text-ink [&>svg]:mt-0.5 [&>svg]:size-4 [&>svg]:shrink-0",
  {
    variants: {
      variant: {
        destructive: "bg-danger/10 [&>svg]:text-danger",
        success: "bg-accent/10 [&>svg]:text-accent",
      },
    },
    defaultVariants: {
      variant: "destructive",
    },
  },
);

function Alert({
  className,
  variant = "destructive",
  role,
  ...props
}: React.ComponentProps<"div"> & VariantProps<typeof alertVariants>) {
  return (
    <div
      data-slot="alert"
      role={role ?? (variant === "success" ? "status" : "alert")}
      className={cn(alertVariants({ variant }), className)}
      {...props}
    />
  );
}

function AlertTitle({ className, ...props }: React.ComponentProps<"div">) {
  return <div data-slot="alert-title" className={cn("font-medium", className)} {...props} />;
}

function AlertDescription({ className, ...props }: React.ComponentProps<"div">) {
  return <div data-slot="alert-description" className={cn("min-w-0 flex-1", className)} {...props} />;
}

export { Alert, AlertTitle, AlertDescription };
