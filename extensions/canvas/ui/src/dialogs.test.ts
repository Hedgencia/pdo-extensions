// The dialogs of Excalidraw tamed (`tameDialogs`): on the DOM its portal
// renders, with the dressing of `excalidraw.css` applied.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import { waitFor } from "@testing-library/react";
import { tameDialogs } from "./dialogs";

const SHEET = readFileSync(join(import.meta.dirname, "..", "excalidraw.css"), "utf8");

/** A dialog of Excalidraw, as its portal renders it; Escape closes it. */
function dialog(content: string): { portal: HTMLElement; closed: () => boolean } {
  const portal = document.createElement("div");
  portal.className = "excalidraw excalidraw-modal-container";
  portal.innerHTML = `<div class="Modal" role="dialog"><div class="Modal__background"></div><div class="Modal__content" tabindex="0"><div class="Island">${content}</div></div></div>`;
  let closed = false;
  portal.querySelector(".Modal")!.addEventListener("keydown", (e) => {
    if ((e as KeyboardEvent).key === "Escape") closed = true;
  });
  document.body.appendChild(portal);
  return { portal, closed: () => closed };
}

const HELP = `<div class="HelpDialog"><div class="HelpDialog__header"><a class="HelpDialog__btn" href="https://docs.excalidraw.com" target="_blank">Documentation</a><a class="HelpDialog__btn" href="https://youtube.com/@excalidraw">YouTube</a></div><h3>Keyboard shortcuts</h3></div>`;

describe("Excalidraw's dialogs tamed", () => {
  let stop: () => void;
  let opener: HTMLButtonElement;
  beforeEach(() => {
    const style = document.createElement("style");
    style.textContent = SHEET;
    document.head.appendChild(style);
    opener = document.createElement("button");
    opener.textContent = "?";
    document.body.appendChild(opener);
    opener.focus();
    stop = tameDialogs(document);
  });
  afterEach(() => {
    stop();
    document.head.innerHTML = "";
    document.body.innerHTML = "";
  });

  it("gives the focus to the Help dialog, its links hidden, so that Escape closes it", async () => {
    const { portal, closed } = dialog(HELP);
    const content = portal.querySelector<HTMLElement>(".Modal__content")!;
    await waitFor(() => expect(document.activeElement).toBe(content));
    content.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    expect(closed()).toBe(true);
  });

  it("keeps Tab inside a dialog that has nothing else to focus", async () => {
    const { portal } = dialog(HELP);
    const content = portal.querySelector<HTMLElement>(".Modal__content")!;
    await waitFor(() => expect(document.activeElement).toBe(content));
    const tab = new KeyboardEvent("keydown", { key: "Tab", bubbles: true, cancelable: true });
    content.dispatchEvent(tab);
    expect(tab.defaultPrevented).toBe(true);
  });

  it("lets Tab move inside a dialog that has fields", async () => {
    const { portal } = dialog(`<input aria-label="name" />`);
    const content = portal.querySelector<HTMLElement>(".Modal__content")!;
    await waitFor(() => expect(document.activeElement).toBe(content));
    const tab = new KeyboardEvent("keydown", { key: "Tab", bubbles: true, cancelable: true });
    content.dispatchEvent(tab);
    expect(tab.defaultPrevented).toBe(false);
  });

  it("leaves the focus where Excalidraw put it in the dialog", async () => {
    const { portal } = dialog(`<button>Save to file</button>`);
    const button = portal.querySelector("button")!;
    button.focus();
    await new Promise((r) => setTimeout(r, 10));
    expect(document.activeElement).toBe(button);
  });

  it("turns the links out of PDO into plain text, the Mermaid ones included", async () => {
    const { portal } = dialog(
      `<div class="ttd-dialog-desc">Only <a href="https://mermaid.js.org/syntax/flowchart.html">Flowchart</a> and <a href="/#/ext/canvas">here</a>.</div>`,
    );
    await waitFor(() => expect(portal.querySelector('a[href^="https:"]')).toBeNull());
    const [external, local] = portal.querySelectorAll("a");
    expect(external).toHaveTextContent("Flowchart");
    expect(external).not.toHaveAttribute("href");
    expect(local).toHaveAttribute("href", "/#/ext/canvas");
  });

  it("stops with the board: a dialog opened after is left alone", async () => {
    stop();
    const { portal } = dialog(HELP);
    await new Promise((r) => setTimeout(r, 10));
    expect(portal.querySelector('a[href="https://docs.excalidraw.com"]')).not.toBeNull();
    expect(document.activeElement).toBe(opener);
  });
});
