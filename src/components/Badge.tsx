import type { ReactNode } from "react";

export type BadgeTone = "dark" | "subtle" | "success" | "warning" | "danger";

export interface BadgeProps {
  tone?: BadgeTone;
  children: ReactNode;
}

export function Badge({ tone = "dark", children }: BadgeProps) {
  return <span className={`badge badge-${tone}`}>{children}</span>;
}
