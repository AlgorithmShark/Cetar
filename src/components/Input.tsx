import type { InputHTMLAttributes } from "react";

export interface InputProps extends InputHTMLAttributes<HTMLInputElement> {
  hasError?: boolean;
}

export function Input({ hasError = false, className = "", ...rest }: InputProps) {
  const errClass = hasError ? "text-input-error" : "";
  return <input className={`text-input ${errClass} ${className}`.trim()} {...rest} />;
}
