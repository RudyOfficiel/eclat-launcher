import type { ComponentPropsWithRef } from "react";
import { cn } from "../../lib/cn";

export function Card({ className, ...props }: ComponentPropsWithRef<"div">) {
  return (
    <div
      className={cn(
        "hairline rounded-[20px] border border-line bg-panel/80 shadow-[var(--shadow-panel)] backdrop-blur-xl",
        className,
      )}
      {...props}
    />
  );
}
