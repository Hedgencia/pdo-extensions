// The dialogs of Excalidraw (Help, Save to, Export image, Mermaid…), which it
// renders in a portal attached to `<body>`, outside the canvas page.
//
// - Their links out of PDO (excalidraw.com, mermaid.js.org…) become plain
//   text: no external service (design of CAN-1, decision 14).
// - A dialog keeps the focus. Excalidraw focuses its first focusable element;
//   when it has none left (the Help dialog, its links hidden), the focus would
//   stay behind it, and Escape would no longer close it. The dialog's content
//   takes the focus then, and Tab does not leave the dialog.

const PORTAL = ".excalidraw-modal-container";
const TABBABLE = 'button, a[href], input, select, textarea, [tabindex]:not([tabindex="-1"])';

/** Whether `el` shows: neither it nor an ancestor is `display: none`. */
function shown(el: Element): boolean {
  for (let e: Element | null = el; e; e = e.parentElement) {
    if (getComputedStyle(e).display === "none") return false;
  }
  return true;
}

/** The elements of a dialog's content that Tab reaches. */
function tabbables(content: Element): HTMLElement[] {
  return Array.from(content.querySelectorAll<HTMLElement>(TABBABLE)).filter(
    (e) => !(e as HTMLButtonElement).disabled && shown(e),
  );
}

function isExternal(link: HTMLAnchorElement, origin: string): boolean {
  try {
    return new URL(link.href, origin).origin !== origin;
  } catch {
    return true;
  }
}

/** Turns the links out of PDO of the open dialogs into plain text. */
function unlink(doc: Document) {
  const origin = doc.defaultView?.location.origin ?? "";
  for (const link of doc.querySelectorAll<HTMLAnchorElement>(`${PORTAL} a[href]`)) {
    if (!isExternal(link, origin)) continue;
    link.removeAttribute("href");
    link.removeAttribute("target");
    link.removeAttribute("rel");
  }
}

/** Gives the focus to the open dialog when nothing in it holds it. */
function focusDialog(doc: Document) {
  const content = doc.querySelector<HTMLElement>(`${PORTAL} .Modal__content`);
  if (!content || content.contains(doc.activeElement)) return;
  content.focus();
}

/**
 * Tames Excalidraw's dialogs in `doc` while the board is open; returns the
 * function that stops.
 */
export function tameDialogs(doc: Document = document): () => void {
  let pending: ReturnType<typeof setTimeout> | null = null;
  const observer = new MutationObserver(() => {
    unlink(doc);
    // After Excalidraw has focused what it could (it waits a tick too).
    if (pending) clearTimeout(pending);
    pending = setTimeout(() => {
      pending = null;
      focusDialog(doc);
    });
  });
  observer.observe(doc.body, { childList: true, subtree: true });

  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key !== "Tab") return;
    const content = (doc.activeElement as Element | null)?.closest(`${PORTAL} .Modal__content`);
    if (content && tabbables(content).length === 0) event.preventDefault();
  };
  doc.addEventListener("keydown", onKeyDown, true);

  unlink(doc);
  return () => {
    observer.disconnect();
    if (pending) clearTimeout(pending);
    doc.removeEventListener("keydown", onKeyDown, true);
  };
}
