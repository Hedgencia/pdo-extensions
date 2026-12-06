import { afterEach, describe, expect, it, vi } from "vitest";
import { collaborators, LiveLink, POINTER_INTERVAL, selectedIds, type LiveHandlers, type Presence } from "./live";
import { FakeSocket } from "./test/fakeSocket";

function handlers() {
  return {
    welcome: vi.fn(),
    scene: vi.fn(),
    elements: vi.fn(),
    presence: vi.fn(),
    left: vi.fn(),
    down: vi.fn(),
    node: vi.fn(),
  } satisfies LiveHandlers;
}

/** A link on a socket just opened, its welcome received. */
function opened(sceneVersion = 4) {
  const socket = new FakeSocket("live c1");
  const on = handlers();
  const link = new LiveLink(socket, on, sceneVersion);
  socket.to("ouvert");
  socket.deliver({ type: "welcome", session: "7", read_only: false, sentence: null });
  return { socket, on, link };
}

const camille: Presence = {
  session: "9",
  actor: "iam:camille",
  name: "Camille Martin",
  avatar_url: null,
  read_only: false,
  pointer: { x: 10, y: 20, tool: "pointer" },
  button: "up",
  selected: ["r1"],
};

afterEach(() => {
  vi.useRealTimers();
});

describe("the live connection of a canvas", () => {
  it("takes its session, and catches up from the scene it loaded, then from nothing after a drop", () => {
    const { socket, on, link } = opened(4);
    expect(link.session).toBe("7");
    expect(on.welcome).toHaveBeenCalledWith("7", false, null);
    expect(socket.sent).toEqual([{ type: "sync", scene_version: 4 }]);

    socket.to("hors_ligne");
    expect(link.session).toBeNull();
    expect(on.down).toHaveBeenCalledTimes(1);

    socket.to("ouvert");
    socket.deliver({ type: "welcome", session: "8", read_only: true, sentence: "You can't edit canvases in Project P. Ask a Maintainer of P." });
    expect(on.welcome).toHaveBeenLastCalledWith("8", true, "You can't edit canvases in Project P. Ask a Maintainer of P.");
    expect(socket.sent.at(-1)).toEqual({ type: "sync", scene_version: null });
  });

  it("hands over what the others save and where they stand", () => {
    const { socket, on } = opened();
    socket.deliver({ type: "elements", scene_version: 5, elements: [{ id: "r1", version: 2, versionNonce: 1 }], background: "#fff" });
    expect(on.elements).toHaveBeenCalledWith([{ id: "r1", version: 2, versionNonce: 1 }], "#fff", 5);
    socket.deliver({ type: "presence", ...camille });
    expect(on.presence).toHaveBeenCalledWith(expect.objectContaining({ name: "Camille Martin", selected: ["r1"] }));
    socket.deliver({ type: "left", session: "9" });
    expect(on.left).toHaveBeenCalledWith("9");
    socket.deliver({ type: "scene", canvas_id: "c1", scene_version: 6, background: null, elements: [], files: [] });
    expect(on.scene).toHaveBeenCalledWith(expect.objectContaining({ scene_version: 6 }));
  });

  it("applies a background only from the latest scene relayed", () => {
    const { socket, on } = opened();
    socket.deliver({ type: "elements", scene_version: 8, elements: [], background: "#0000ff" });
    socket.deliver({ type: "elements", scene_version: 7, elements: [{ id: "x", version: 1, versionNonce: 1 }], background: "#ff0000" });
    expect(on.elements).toHaveBeenLastCalledWith([{ id: "x", version: 1, versionNonce: 1 }], null, 7);
  });

  it("sends its pointer at most every interval, the last one kept, a click at once", () => {
    vi.useFakeTimers();
    const { socket, link } = opened();
    socket.sent = [];
    link.pointer({ x: 1, y: 1, tool: "pointer" }, "up");
    link.pointer({ x: 2, y: 2, tool: "pointer" }, "up");
    link.pointer({ x: 3, y: 3, tool: "pointer" }, "up");
    expect(socket.sent).toEqual([{ type: "pointer", x: 1, y: 1, tool: "pointer", button: "up" }]);
    vi.advanceTimersByTime(POINTER_INTERVAL);
    expect(socket.sent.at(-1)).toEqual({ type: "pointer", x: 3, y: 3, tool: "pointer", button: "up" });
    expect(socket.sent).toHaveLength(2);
    link.pointer({ x: 4, y: 4, tool: "pointer" }, "down");
    expect(socket.sent.at(-1)).toMatchObject({ x: 4, button: "down" });
  });

  it("sends its selection when it changes, and again after a drop", () => {
    const { socket, link } = opened();
    socket.sent = [];
    link.selection(["b", "a"]);
    link.selection(["a", "b"]);
    expect(socket.sent).toEqual([{ type: "selection", ids: ["a", "b"] }]);
    socket.to("hors_ligne");
    socket.to("ouvert");
    socket.deliver({ type: "welcome", session: "8", read_only: false, sentence: null });
    expect(socket.sent.at(-1)).toEqual({ type: "selection", ids: ["a", "b"] });
  });

  it("closes its socket", () => {
    const { socket, link } = opened();
    link.close();
    expect(socket.closed).toBe(true);
  });
});

describe("the others as Excalidraw draws them", () => {
  it("are named pointers with their selection, one colour per person", () => {
    const map = collaborators(new Map([["9", camille]]));
    expect(map.get("9" as never)).toEqual({
      id: "iam:camille",
      socketId: "9",
      username: "Camille Martin",
      avatarUrl: undefined,
      pointer: { x: 10, y: 20, tool: "pointer" },
      button: "up",
      selectedElementIds: { r1: true },
    });
  });

  it("reads Excalidraw's selection", () => {
    expect(selectedIds({ a: true, b: false, c: true })).toEqual(["a", "c"]);
  });

  it("hands over the changes of the canvas's nodes", () => {
    const { socket, on } = opened();
    socket.deliver({ type: "node", node: { id: "n1", state: "awaiting_user" } });
    socket.deliver({ type: "node" });
    expect(on.node).toHaveBeenCalledTimes(1);
    expect(on.node).toHaveBeenCalledWith({ id: "n1", state: "awaiting_user" });
  });
});
