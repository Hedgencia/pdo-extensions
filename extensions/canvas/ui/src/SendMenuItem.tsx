// « Send to node… » at the top of Excalidraw's context menu (design of CAN-1,
// decision 9), in the accent colour, with its shortcut, when the selection
// holds something else than nodes. Excalidraw 0.18 has no API to add an entry
// to its menu: as for the node tools (NodeTools.tsx), the entry is rendered in
// a slot this module puts at the top of the menu each time Excalidraw opens
// it (a MutationObserver), followed by a separator.
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";

/** Excalidraw's context menu. */
const MENU = "ul.context-menu";

/** The shortcut, as the menu shows it. */
export const SEND_SHORTCUT = "Ctrl+Shift+Enter";

/**
 * Excalidraw fits its menu in the board once, before the entry is added: a
 * menu opened near the bottom edge is raised by what the entry adds.
 */
export function refit(slot: HTMLElement) {
  const popover = slot.closest<HTMLElement>(".popover");
  if (!popover) return;
  const bottom = slot.closest(".excalidraw")?.getBoundingClientRect().bottom ?? window.innerHeight;
  const overflow = popover.getBoundingClientRect().bottom - bottom;
  const top = Number.parseFloat(popover.style.top);
  if (overflow > 0 && Number.isFinite(top)) popover.style.top = `${Math.max(10, top - overflow)}px`;
}

/**
 * The slot of the entry in Excalidraw's context menu, under `root`, while the
 * menu is open and `wanted()` says the selection may be sent; `null`
 * otherwise.
 */
export function useContextMenuSlot(root: HTMLElement | null, wanted: () => boolean): HTMLElement | null {
  const [slot, setSlot] = useState<HTMLElement | null>(null);
  const wantedRef = useRef(wanted);
  wantedRef.current = wanted;
  useEffect(() => {
    if (!root) return;
    const own = document.createElement("li");
    own.className = "pdo-send-to-node";
    own.dataset.testid = "send-to-node";
    const separator = document.createElement("hr");
    separator.className = "context-menu-item-separator";
    const place = () => {
      const menu = root.querySelector(MENU);
      if (!menu || !wantedRef.current()) {
        own.remove();
        separator.remove();
        setSlot(null);
        return;
      }
      if (menu.firstChild !== own) {
        menu.prepend(own, separator);
        // Opened again: the entry is drawn already (else, once drawn, below).
        if (own.firstChild) refit(own);
      }
      setSlot(own);
    };
    // A menu opens or closes: one check per frame at most, a cheap one while
    // nothing changed.
    let frame: number | null = null;
    const observer = new MutationObserver(() => {
      if (frame !== null) return;
      frame = requestAnimationFrame(() => {
        frame = null;
        const menu = root.querySelector(MENU);
        if (menu ? menu.firstChild === own : !own.isConnected) return;
        place();
      });
    });
    observer.observe(root, { childList: true, subtree: true });
    return () => {
      observer.disconnect();
      if (frame !== null) cancelAnimationFrame(frame);
      own.remove();
      separator.remove();
    };
  }, [root]);
  return slot;
}

export default function SendMenuItem({ slot, onSend }: { slot: HTMLElement | null; onSend: () => void }) {
  // Once the entry is drawn: its height is known.
  useLayoutEffect(() => {
    if (slot) refit(slot);
  }, [slot]);
  if (!slot) return null;
  return createPortal(
    <button type="button" className="context-menu-item" onClick={onSend}>
      <div className="context-menu-item__label">Send to node…</div>
      <kbd className="context-menu-item__shortcut">{SEND_SHORTCUT}</kbd>
    </button>,
    slot,
  );
}
