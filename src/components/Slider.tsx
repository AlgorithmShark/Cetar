import type { InputHTMLAttributes } from "react";

export interface SliderProps extends Omit<InputHTMLAttributes<HTMLInputElement>, "type"> {
  tone?: "default" | "accent" | "success";
}

export function Slider({ tone = "default", className = "", ...rest }: SliderProps) {
  const toneClass = tone === "default" ? "" : `flat-slider-${tone}`;
  return (
    <input type="range" className={`flat-slider ${toneClass} ${className}`.trim()} {...rest} />
  );
}
