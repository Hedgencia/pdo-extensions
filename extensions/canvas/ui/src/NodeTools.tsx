// The Agent and Terminal tools (design of CAN-1, decision 1), in Excalidraw's
// toolbar after the eraser, dressed as its own tools. Excalidraw 0.18 has no
// API to add a tool to its bar: the tools are rendered in a slot this module
// puts after the eraser, and puts back whenever Excalidraw rebuilds its bar (a
// MutationObserver). No keyboard shortcut (T is the Text tool). Who may not
// open a Terminal sees its tool greyed: its tooltip and a click say why, in
// the sentence of the refusal.
import { useEffect, useState } from "react";
import { createPortal } from "react-dom";
import { Bot, SquareTerminal } from "lucide-react";
import { toast } from "@pdo/extension-ui";
import type { NodeKind } from "./api";

/** Where Excalidraw's eraser tool is, in its bar. */
const ERASER = "[data-testid='toolbar-eraser']";

/**
 * The slot of the tools in Excalidraw's bar, under `root`: kept right after
 * the eraser, wherever Excalidraw re-renders its bar. `null` while there is
 * no bar (view mode, before the first render).
 */
export function useToolbarSlot(root: HTMLElement | null): HTMLElement | null {
  const [slot, setSlot] = useState<HTMLElement | null>(null);
  useEffect(() => {
    if (!root) return;
    const own = document.createElement("span");
    own.className = "pdo-node-tools";
    own.dataset.testid = "node-tools";
    const place = () => {
      const eraser = root.querySelector(ERASER)?.closest("label");
      if (!eraser) {
        if (own.isConnected) own.remove();
        setSlot(null);
        return;
      }
      if (eraser.nextSibling !== own) eraser.after(own);
      setSlot(own);
    };
    place();
    // The board's subtree changes a lot (the nodes' terminals): one check per
    // frame at most, and a cheap one while the slot is in place.
    let frame: number | null = null;
    const observer = new MutationObserver(() => {
      if (frame !== null) return;
      frame = requestAnimationFrame(() => {
        frame = null;
        const previous = own.previousElementSibling;
        if (own.isConnected && previous?.querySelector(ERASER)) return;
        place();
      });
    });
    observer.observe(root, { childList: true, subtree: true });
    return () => {
      observer.disconnect();
      if (frame !== null) cancelAnimationFrame(frame);
      own.remove();
    };
  }, [root]);
  return slot;
}

function Tool({
  kind,
  label,
  icon: Icon,
  active,
  refusal,
  onPick,
}: {
  kind: NodeKind;
  label: string;
  icon: typeof Bot;
  active: boolean;
  /** Why the caller may not pose this node; `undefined` when it may. */
  refusal?: string;
  onPick: (kind: NodeKind) => void;
}) {
  const disabled = refusal !== undefined;
  return (
    <label
      className="ToolIcon Shape pdo-node-tool"
      title={refusal ?? `${label} node — click, then click on the canvas`}
      aria-disabled={disabled || undefined}
      data-testid={`toolbar-node-${kind}`}
      onClick={(e) => {
        if (!disabled) return;
        e.preventDefault();
        toast(refusal, "info");
      }}
    >
      <input
        className="ToolIcon_type_radio ToolIcon_size_medium"
        type="radio"
        name="pdo-node-tool"
        aria-label={`${label} node`}
        checked={active}
        disabled={disabled}
        onChange={() => onPick(kind)}
      />
      <div className="ToolIcon__icon" aria-hidden>
        <Icon size={16} strokeWidth={1.75} />
      </div>
    </label>
  );
}

export default function NodeTools({
  slot,
  placing,
  terminalRefusal,
  onPick,
}: {
  slot: HTMLElement | null;
  /** The tool picked, waiting for a click on the canvas. */
  placing: NodeKind | null;
  /** Why the caller may not open a Terminal; `undefined` when it may. */
  terminalRefusal?: string;
  onPick: (kind: NodeKind) => void;
}) {
  if (!slot) return null;
  return createPortal(
    <>
      <div className="App-toolbar__divider" />
      <Tool kind="agent" label="Agent" icon={Bot} active={placing === "agent"} onPick={onPick} />
      <Tool
        kind="terminal"
        label="Terminal"
        icon={SquareTerminal}
        active={placing === "terminal"}
        refusal={terminalRefusal}
        onPick={onPick}
      />
    </>,
    slot,
  );
}
