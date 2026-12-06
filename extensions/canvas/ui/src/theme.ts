// The mode of PDO, which the canvas follows (Excalidraw's own toggle is
// removed): the core writes it, resolved, on `<html data-mode>` (ADR-0093 of
// the core). The Theme (`data-theme`) changes the palette only: the canvas
// reads it through the core's tokens (excalidraw.css), never here.
import { useSyncExternalStore } from "react";

export type Theme = "light" | "dark";

function read(): Theme {
  return document.documentElement.getAttribute("data-mode") === "light" ? "light" : "dark";
}

function subscribe(onChange: () => void): () => void {
  const observer = new MutationObserver(onChange);
  observer.observe(document.documentElement, { attributes: true, attributeFilter: ["data-mode"] });
  return () => observer.disconnect();
}

/** PDO's mode, kept up to date: Excalidraw's `theme`. */
export function useTheme(): Theme {
  return useSyncExternalStore(subscribe, read, () => "dark");
}
