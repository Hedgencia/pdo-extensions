// The detail of a Node de canvas (CAN-7, design of CAN-1, decision 8): a
// 400 px drawer at the right of the Canvas, over it, opened and closed by
// Details in the node's header. It composes the core's bricks of the node's
// Session hébergée (each follows the session live): its head (name, state,
// harness, « Agent · how long · on <Canvas> »), its gestures (Go to node and
// Full screen, the canvas's, then Terminate or Relaunch, the core's), its tabs
// Details, Events and those of `session/detail`. Details: « Waiting for you »
// and the question while it waits, its Artefacts live, its Zoom du terminal
// (« same for everyone watching »), the session, its configuration (« applies
// at next relaunch »).
import { useContext, useEffect } from "react";
import { Crosshair, Maximize2, PanelRight, X } from "lucide-react";
import {
  Button,
  IconButton,
  LiveArtifacts,
  SessionActions,
  SessionConfig,
  SessionHeader,
  SessionInfo,
  SessionTabs,
  SessionWaiting,
  TerminalZoom,
} from "@pdo/extension-ui";
import type { CanvasNode } from "./api";
import { NodesContext } from "./NodeCard";

/**
 * Whether Escape belongs to what has the focus outside the drawer: Excalidraw
 * (a tool, a selection, a node's terminal or form), a field being typed in.
 */
function escapeIsTheirs(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (target.closest("[data-testid='node-drawer']")) return false;
  return (
    !!target.closest(".excalidraw, .xterm") ||
    target.isContentEditable ||
    target.tagName === "INPUT" ||
    target.tagName === "TEXTAREA" ||
    target.tagName === "SELECT"
  );
}

/**
 * Whether a popup on screen (a menu, a dialog) takes Escape first. Excalidraw
 * keeps empty dialogs in the page while an element is selected (its colour
 * pickers, 0 px wide): only one that shows counts.
 */
export function popupOpen(doc: Document = document): boolean {
  return Array.from(doc.querySelectorAll(".d-pop, [role='menu'], dialog[open], [role='dialog']")).some((el) => {
    const box = el.getBoundingClientRect();
    return box.width > 0 && box.height > 0;
  });
}

/** Its width: what it hides of the Canvas at the right. */
export const DRAWER_WIDTH = 400;

export default function NodeDrawer({
  nodeId,
  canvasName,
  onClose,
  onGoTo,
  onFullScreen,
}: {
  nodeId: string;
  canvasName: string;
  onClose: () => void;
  /** Centres the node on the Canvas and focuses its terminal. */
  onGoTo: (id: string) => void;
  /** The node's full screen on the Canvas, once the board offers one. */
  onFullScreen?: (id: string) => void;
}) {
  const context = useContext(NodesContext);
  const node = context?.nodes.get(nodeId) ?? null;
  const session = node?.session?.id ?? null;

  // A node that lost its session (gone, back to not started) has nothing to detail.
  useEffect(() => {
    if (!session) onClose();
  }, [session, onClose]);

  // Escape closes it, unless Excalidraw or a field outside it takes the key.
  // Heard before the page's shell, which would close the whole page.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape" || escapeIsTheirs(e.target)) return;
      if (popupOpen()) return;
      e.preventDefault();
      onClose();
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [onClose]);

  if (!node || !session) return null;
  return (
    <aside
      className="absolute top-0 right-0 bottom-0 z-20 flex max-w-full flex-col overflow-y-auto border-l border-line bg-surface-1 text-text"
      aria-label={`Details of ${node.name}`}
      style={{ width: DRAWER_WIDTH }}
      data-canvas-escape="local"
      data-testid="node-drawer"
      data-node={node.id}
      data-state={node.state}
    >
      <SessionHeader
        session={session}
        name={node.name}
        context={`on ${canvasName}`}
        actions={<IconButton icon={X} label="Close details" size="sm" onClick={onClose} data-testid="node-drawer-close" />}
      />
      <SessionActions session={session}>
        <Button size="sm" icon={Crosshair} onClick={() => onGoTo(node.id)} data-testid="node-drawer-go-to">
          Go to node
        </Button>
        {onFullScreen && (
          <Button size="sm" icon={Maximize2} onClick={() => onFullScreen(node.id)} data-testid="node-drawer-full-screen">
            Full screen
          </Button>
        )}
      </SessionActions>
      <SessionTabs
        session={session}
        details={[
          <SessionWaiting key="waiting" session={session} />,
          <LiveArtifacts key="live" session={session} />,
          <div key="zoom" className="px-4 py-3">
            <TerminalZoom session={session} />
          </div>,
          <SessionInfo key="info" session={session} />,
          <SessionConfig key="config" session={session} />,
        ]}
      />
    </aside>
  );
}

/** Details, in a node's header: opens its drawer, or closes it when open. */
export function DetailsButton({ node }: { node: CanvasNode }) {
  const context = useContext(NodesContext);
  if (!context?.showDetails || !node.session) return null;
  const open = context.details === node.id;
  return (
    <IconButton
      icon={PanelRight}
      label="Details"
      size="sm"
      pressed={open}
      className="pdo-node-live"
      onClick={() => context.showDetails?.(open ? null : node.id)}
      data-testid="node-details"
    />
  );
}
