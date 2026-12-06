// The live connection of an open Canvas (ADR-0011): the protocol of
// `/ext/canvas/v1/canvases/{id}/live` (extensions/canvas/src/adapters/live.rs),
// outside React and Excalidraw. The daemon relays what the others save, where
// they stand and the changes of the Canvas's nodes; this browser says where it
// stands, its pointer at most every POINTER_INTERVAL ms. Its drawing goes through the HTTP save.
import type { ProbedSocket } from "@pdo/extension-ui";
import type { Collaborator, SocketId } from "@excalidraw/excalidraw/types";
import type { CanvasNode, Scene, StoredElement } from "./api";

/** The shortest gap between two pointers sent, in ms. */
export const POINTER_INTERVAL = 50;

export interface Pointer {
  x: number;
  y: number;
  tool: "pointer" | "laser";
}

/** Another present on the Canvas, as the daemon names it. */
export interface Presence {
  session: string;
  /** Its Actor (`iam:alice`): one colour per person. */
  actor: string;
  name: string;
  avatar_url: string | null;
  read_only: boolean;
  pointer: Pointer | null;
  button: "up" | "down";
  selected: string[];
}

export interface LiveHandlers {
  /** The connection is open (again): the session to put on the saves, and why it only looks (the sentence a person reads). */
  welcome(session: string, readOnly: boolean, sentence: string | null): void;
  /** The whole scene: it moved while this browser did not follow. */
  scene(scene: Scene): void;
  /** Elements another saved, the background when it changed, and the scene's version they make. */
  elements(elements: StoredElement[], background: string | null, version: number): void;
  presence(presence: Presence): void;
  left(session: string): void;
  /** A node of the Canvas changed (posed, started, waiting, ended…), whoever changed it. */
  node?(node: CanvasNode): void;
  /** The connection dropped: who is present is unknown until it reopens. */
  down(): void;
}

export class LiveLink {
  /** The session of this browser while the connection is open. */
  session: string | null = null;
  private welcomed = false;
  /** The latest scene version relayed: an older background is not applied. */
  private latestVersion = Number.NEGATIVE_INFINITY;
  private lastPointerAt = Number.NEGATIVE_INFINITY;
  private pendingPointer: { pointer: Pointer; button: "up" | "down" } | null = null;
  private lastButton: "up" | "down" = "up";
  private pointerTimer: ReturnType<typeof setTimeout> | null = null;
  private selected: string[] = [];
  private readonly unsubscribe: (() => void)[];
  private readonly socket: ProbedSocket;
  private readonly handlers: LiveHandlers;
  private readonly sceneVersion: number;

  /** `sceneVersion`: the version of the scene this browser loaded. */
  constructor(socket: ProbedSocket, handlers: LiveHandlers, sceneVersion: number) {
    this.socket = socket;
    this.handlers = handlers;
    this.sceneVersion = sceneVersion;
    this.unsubscribe = [
      socket.onMessage((data) => {
        if (typeof data === "string") this.receive(data);
      }),
      socket.onState((state) => {
        if (state === "ouvert" || this.session === null) return;
        this.session = null;
        handlers.down();
      }),
    ];
  }

  private receive(text: string) {
    let message: Record<string, unknown>;
    try {
      message = JSON.parse(text);
    } catch {
      return;
    }
    switch (message.type) {
      case "welcome": {
        this.session = String(message.session);
        // The first time, the scene loaded may already be current; after a
        // drop, the whole scene comes back.
        this.send({ type: "sync", scene_version: this.welcomed ? null : this.sceneVersion });
        this.welcomed = true;
        if (this.selected.length > 0) this.send({ type: "selection", ids: this.selected });
        this.handlers.welcome(this.session, message.read_only === true, (message.sentence as string | null) ?? null);
        break;
      }
      case "scene":
        this.latestVersion = Math.max(this.latestVersion, Number(message.scene_version));
        this.handlers.scene(message as unknown as Scene);
        break;
      case "elements": {
        // Two saves may be relayed out of order: the Elements reconcile by
        // their version, the background goes with the latest scene.
        const version = typeof message.scene_version === "number" ? message.scene_version : this.latestVersion;
        const latest = version >= this.latestVersion;
        this.latestVersion = Math.max(this.latestVersion, version);
        this.handlers.elements(
          (message.elements as StoredElement[]) ?? [],
          latest ? ((message.background as string | null) ?? null) : null,
          version,
        );
        break;
      }
      case "presence":
        this.handlers.presence(message as unknown as Presence);
        break;
      case "left":
        this.handlers.left(String(message.session));
        break;
      case "node":
        if (message.node && typeof message.node === "object") this.handlers.node?.(message.node as CanvasNode);
        break;
    }
  }

  private send(message: unknown) {
    this.socket.send(JSON.stringify(message));
  }

  /** Where this browser's pointer is: sent at once when the button changes, otherwise at most every POINTER_INTERVAL ms. */
  pointer(pointer: Pointer, button: "up" | "down") {
    this.pendingPointer = { pointer, button };
    const now = Date.now();
    const wait = POINTER_INTERVAL - (now - this.lastPointerAt);
    if (button !== this.lastButton || wait <= 0) {
      this.flushPointer();
    } else if (!this.pointerTimer) {
      this.pointerTimer = setTimeout(() => this.flushPointer(), wait);
    }
  }

  private flushPointer() {
    if (this.pointerTimer) clearTimeout(this.pointerTimer);
    this.pointerTimer = null;
    const pending = this.pendingPointer;
    if (!pending) return;
    this.pendingPointer = null;
    this.lastPointerAt = Date.now();
    this.lastButton = pending.button;
    this.send({ type: "pointer", ...pending.pointer, button: pending.button });
  }

  /** The Elements this browser has selected: sent when they change. */
  selection(ids: string[]) {
    const sorted = [...ids].sort();
    if (sorted.join("\u0000") === this.selected.join("\u0000")) return;
    this.selected = sorted;
    this.send({ type: "selection", ids: sorted });
  }

  close() {
    if (this.pointerTimer) clearTimeout(this.pointerTimer);
    for (const off of this.unsubscribe) off();
    this.socket.close();
  }
}

/** The ids Excalidraw has selected in `selectedElementIds`. */
export function selectedIds(selected: Readonly<Record<string, boolean>>): string[] {
  return Object.keys(selected).filter((id) => selected[id]);
}

/** How Excalidraw draws `presence`: its named pointer, its selection, its avatar. */
export function toCollaborator(presence: Presence): Collaborator {
  return {
    id: presence.actor,
    socketId: presence.session as SocketId,
    username: presence.name,
    avatarUrl: presence.avatar_url ?? undefined,
    pointer: presence.pointer ?? undefined,
    button: presence.button,
    selectedElementIds: Object.fromEntries(presence.selected.map((id) => [id, true as const])),
  };
}

/** The others present, as Excalidraw keeps them: `presences` by session. */
export function collaborators(presences: ReadonlyMap<string, Presence>): Map<SocketId, Collaborator> {
  return new Map([...presences.values()].map((p) => [p.session as SocketId, toCollaborator(p)]));
}
