import { ChevronDown } from "lucide-react";
import type { CSSProperties, ReactNode } from "react";

interface SelectFieldProps {
  label: string;
  value: string | number;
  onChange: (value: string) => void;
  children: ReactNode;
  className?: string;
  wrapperClassName?: string;
  style?: CSSProperties;
  chevronColor?: string;
}

/** Native select with the prototype's dark pill look and a custom chevron. */
export function SelectField({
  label,
  value,
  onChange,
  children,
  className = "",
  wrapperClassName = "",
  style,
  chevronColor = "#9aa1b4",
}: SelectFieldProps) {
  return (
    <div className={`relative inline-flex ${wrapperClassName}`}>
      <select
        aria-label={label}
        value={value}
        onChange={(event) => onChange(event.target.value)}
        style={style}
        className={`focus-ring cursor-pointer appearance-none rounded-xl border border-[#232735] bg-[#13151d] pr-9 pl-3 text-sm text-[#f3f4f8] transition-colors hover:border-[#4a5069] [&>option]:bg-[#161923] [&>option]:text-[#f3f4f8] ${className}`}
      >
        {children}
      </select>
      <ChevronDown
        aria-hidden
        className="pointer-events-none absolute top-1/2 right-3 h-4 w-4 -translate-y-1/2"
        style={{ color: chevronColor }}
      />
    </div>
  );
}
