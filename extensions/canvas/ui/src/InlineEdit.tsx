import { useEffect, useRef } from "react";
import { cn } from "./cn";

/**
 * A field that opens in place of a label (pm's): Enter commits, Escape
 * cancels, losing the focus commits a changed, non-empty text. It handles
 * Escape itself (`data-canvas-escape="local"`): the page closes nothing else.
 */
export default function InlineEdit({
  value,
  label,
  onCommit,
  onDone,
  className,
}: {
  value: string;
  label: string;
  onCommit: (text: string) => void;
  onDone: () => void;
  className?: string;
}) {
  const ref = useRef<HTMLInputElement>(null);
  // Escape or Enter already concluded: the blur that follows commits nothing.
  const concluded = useRef(false);
  useEffect(() => {
    ref.current?.focus();
    ref.current?.select();
  }, []);
  return (
    <input
      ref={ref}
      defaultValue={value}
      aria-label={label}
      data-canvas-escape="local"
      onKeyDown={(e) => {
        const text = e.currentTarget.value.trim();
        if (e.key === "Enter") {
          e.preventDefault();
          if (!text) return;
          concluded.current = true;
          if (text !== value) onCommit(text);
          onDone();
        }
        if (e.key === "Escape") {
          e.preventDefault();
          concluded.current = true;
          onDone();
        }
      }}
      onBlur={(e) => {
        const text = e.currentTarget.value.trim();
        if (!concluded.current && text && text !== value) onCommit(text);
        onDone();
      }}
      className={cn("w-full rounded border border-primary bg-surface-1 px-2 py-1 text-sm text-text outline-none", className)}
    />
  );
}
