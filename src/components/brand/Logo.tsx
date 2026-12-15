import { useId } from "react";
import { cn } from "../../lib/cn";

export function LogoMark({ className }: { className?: string }) {
  const rawId = useId();
  const gradientId = `eclat-${rawId.replace(/[^a-zA-Z0-9_-]/g, "")}`;

  return (
    <svg
      viewBox="0 0 64 64"
      role="img"
      aria-label="Éclat Launcher"
      className={cn("shrink-0", className)}
    >
      <defs>
        <linearGradient
          id={gradientId}
          x1="8"
          y1="4"
          x2="56"
          y2="60"
          gradientUnits="userSpaceOnUse"
        >
          <stop stopColor="#FFD98A" />
          <stop offset="0.45" stopColor="#F5A524" />
          <stop offset="1" stopColor="#E5761A" />
        </linearGradient>
      </defs>
      <path
        d="M32 2L38.4 25.6L62 32L38.4 38.4L32 62L25.6 38.4L2 32L25.6 25.6L32 2Z"
        fill={`url(#${gradientId})`}
      />
      <path
        d="M32 19.5L36.2 27.8L44.5 32L36.2 36.2L32 44.5L27.8 36.2L19.5 32L27.8 27.8L32 19.5Z"
        fill="var(--bg)"
        fillOpacity="0.9"
      />
      <path
        d="M32 26L33.8 30.2L38 32L33.8 33.8L32 38L30.2 33.8L26 32L30.2 30.2L32 26Z"
        fill={`url(#${gradientId})`}
        fillOpacity="0.95"
      />
    </svg>
  );
}
