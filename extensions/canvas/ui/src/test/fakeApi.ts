// A fake client of the API of canvas, in memory, with the daemon's rules that
// the page relies on: the lists, the Trash, a Canvas in at most one Projet, the
// nodes posed, started, ended, relaunched (a full Cap refuses) and copied,
// ended with their Canvas moved to the Trash, the images sent to a running
// Agent (`refuseSend`: the core refuses to type).
import type { Api, Canvas, CanvasNode, HarnessCatalog, NodeForm, Project, Rights, Scene, SendTarget } from "../api";
import { ApiError } from "../api";
import { FakeSocket } from "./fakeSocket";

const ALL: Rights = { write: true, trash: true, restore: true, purge: true, open_terminal: true, choose_folder: true };

export class FakeApi implements Api {
  store: Canvas[] = [];
  coreProjects: Project[] = [];
  /** The rights every Canvas gets, unless a test says otherwise. */
  rights: Rights = ALL;
  calls: string[] = [];
  /** The sockets of the page's list (`events`), in order. */
  eventSockets: FakeSocket[] = [];
  /** The live sockets of the open Canvases, in order. */
  liveSockets: FakeSocket[] = [];
  /** The nodes, by id. */
  nodeStore = new Map<string, CanvasNode>();
  /** A full Cap: Start and Relaunch are refused. */
  capFull = false;
  catalog: HarnessCatalog = { harnesses: [], defaultHarness: null, defaultModels: {} };
  /** The images sent, in order: to which node, named how. */
  sent: { node: string; name: string; image: Blob }[] = [];
  /** Why the core refuses to type in a session; `null`: it types. */
  refuseSend: string | null = null;
  /** Why a creation is refused, by Projet (`""`: outside any); absent: allowed. */
  createRefusals: Record<string, string> = {};
  private next = 1;

  constructor(projects: Project[] = []) {
    this.coreProjects = projects;
  }

  /** A Canvas already there. */
  add(name: string, projectId: string | null = null, extra: Partial<Canvas> = {}): Canvas {
    const id = `c${this.next++}`;
    const canvas: Canvas = {
      id,
      name,
      project_id: projectId,
      project_name: this.coreProjects.find((p) => p.id === projectId)?.name ?? null,
      background: null,
      scene_version: 0,
      created_at: "2026-10-28T10:00:00.000Z",
      created_by: "local-operator",
      updated_at: "2026-10-28T10:00:00.000Z",
      trashed_at: null,
      trashed_by: null,
      link: `#/ext/canvas/topbar/end/${id}`,
      rights: this.rights,
      nodes: { active: 0, awaiting: 0 },
      ...extra,
    };
    this.store.push(canvas);
    return canvas;
  }

  private find(id: string): Canvas {
    const canvas = this.store.find((c) => c.id === id);
    if (!canvas) throw new ApiError(`no canvas \`${id}\``, "not_found", 404);
    return canvas;
  }

  private change(id: string, change: Partial<Canvas>): Canvas {
    const canvas = { ...this.find(id), ...change };
    this.store = this.store.map((c) => (c.id === id ? canvas : c));
    return canvas;
  }

  async canvases() {
    return this.store.filter((c) => !c.trashed_at);
  }
  async trash() {
    return this.store.filter((c) => c.trashed_at);
  }
  async canvas(id: string) {
    return this.find(id);
  }
  async create(name: string, projectId: string | null) {
    this.calls.push(`create ${name} ${projectId}`);
    return this.add(name, projectId);
  }
  async rename(id: string, name: string) {
    this.calls.push(`rename ${id} ${name}`);
    return this.change(id, { name });
  }
  async attach(id: string, projectId: string | null) {
    this.calls.push(`attach ${id} ${projectId}`);
    return this.change(id, {
      project_id: projectId,
      project_name: this.coreProjects.find((p) => p.id === projectId)?.name ?? null,
    });
  }
  async moveToTrash(id: string) {
    this.calls.push(`trash ${id}`);
    // Its active nodes end with it.
    for (const node of this.nodeStore.values()) {
      if (node.canvas_id === id && ["starting", "running", "awaiting_user"].includes(node.state)) {
        this.nodeStore.set(node.id, { ...node, state: "ended" });
      }
    }
    return this.change(id, { trashed_at: new Date().toISOString(), trashed_by: "local-operator" });
  }
  async restore(id: string) {
    this.calls.push(`restore ${id}`);
    return this.change(id, { trashed_at: null, trashed_by: null });
  }
  async purge(id: string) {
    this.calls.push(`purge ${id}`);
    this.store = this.store.filter((c) => c.id !== id);
  }
  async createRefusal(projectId: string | null) {
    return this.createRefusals[projectId ?? ""] ?? null;
  }
  async scene(id: string): Promise<Scene> {
    return { canvas_id: id, scene_version: 0, background: null, elements: [], files: [], render_version: null };
  }
  async saveScene() {
    return { applied: 0, scene_version: 0, stale: [] };
  }
  async putFile() {}
  async putRender(_id: string, sceneVersion: number) {
    return { kept: true, scene_version: sceneVersion };
  }
  async file(): Promise<Blob> {
    return new Blob([]);
  }
  async projects() {
    return this.coreProjects;
  }
  /** A node already there, on `canvasId`. */
  addNode(canvasId: string, extra: Partial<CanvasNode> = {}): CanvasNode {
    const id = `n${this.next++}`;
    const node: CanvasNode = {
      id,
      canvas_id: canvasId,
      kind: "agent",
      name: `Agent ${this.nodeStore.size + 1}`,
      folder: null,
      config: { harness: null, model: null, effort: null, prompt: null },
      state: "not_started",
      session: null,
      link: `pdo-canvas-node:${id}`,
      created_at: "2026-10-29T10:00:00.000Z",
      created_by: "local-operator",
      updated_at: "2026-10-29T10:00:00.000Z",
      ...extra,
    };
    this.nodeStore.set(id, node);
    return node;
  }

  private node(id: string): CanvasNode {
    const node = this.nodeStore.get(id);
    if (!node) throw new ApiError(`no node \`${id}\``, "not_found", 404);
    return node;
  }

  private changeNodeTo(id: string, change: Partial<CanvasNode>): CanvasNode {
    const node = { ...this.node(id), ...change };
    this.nodeStore.set(id, node);
    return node;
  }

  private running(id: string): Partial<CanvasNode> {
    if (this.capFull) {
      throw new ApiError("session cap reached (20/20 live sessions)", "session_cap", 409);
    }
    return {
      state: "running",
      session: {
        id: `pdo-hosted-${id}`,
        cwd: "/code/app",
        started_by: null,
        end_reason: null,
        wait_message: null,
        terminal_zoom: 100,
        started_at: "2026-10-29T10:00:00.000Z",
        updated_at: "2026-10-29T10:00:00.000Z",
      },
    };
  }

  async nodes(canvasId: string) {
    return [...this.nodeStore.values()].filter((n) => n.canvas_id === canvasId);
  }
  async createNode(canvasId: string, form: NodeForm) {
    this.calls.push(`createNode ${canvasId} ${form.kind}`);
    return this.addNode(canvasId, { kind: form.kind ?? "agent" });
  }
  private applied(id: string, form: NodeForm): Partial<CanvasNode> {
    const node = this.node(id);
    const { kind: _kind, name, folder, ...config } = form;
    return {
      ...(name !== undefined ? { name } : {}),
      ...(folder !== undefined ? { folder } : {}),
      config: { ...node.config, ...config },
    };
  }
  async changeNode(id: string, form: NodeForm) {
    this.calls.push(`changeNode ${id} ${JSON.stringify(form)}`);
    return this.changeNodeTo(id, this.applied(id, form));
  }
  async startNode(id: string, form: NodeForm) {
    this.calls.push(`startNode ${id} ${JSON.stringify(form)}`);
    const running = this.running(id);
    return this.changeNodeTo(id, { ...this.applied(id, form), ...running });
  }
  async terminateNode(id: string) {
    this.calls.push(`terminateNode ${id}`);
    const node = this.node(id);
    return this.changeNodeTo(id, {
      state: "ended",
      session: node.session && { ...node.session, end_reason: "terminated" },
    });
  }
  async relaunchNode(id: string) {
    this.calls.push(`relaunchNode ${id}`);
    return this.changeNodeTo(id, this.running(id));
  }
  async copyNode(id: string, canvasId: string) {
    this.calls.push(`copyNode ${id} ${canvasId}`);
    const { kind, name, folder, config } = this.node(id);
    return this.addNode(canvasId, { kind, name: `${name} (copy)`, folder, config });
  }
  async sendTargets(): Promise<SendTarget[]> {
    const live = this.store.filter((c) => !c.trashed_at);
    return [...this.nodeStore.values()]
      .filter((n) => n.kind === "agent" && (n.state === "running" || n.state === "awaiting_user"))
      .flatMap((n) => {
        const canvas = live.find((c) => c.id === n.canvas_id);
        return canvas ? [{ ...n, canvas_name: canvas.name }] : [];
      });
  }
  async sendToNode(id: string, image: Blob, name: string) {
    this.calls.push(`sendToNode ${id} ${name}`);
    if (this.refuseSend) throw new ApiError(this.refuseSend, "operation_refused", 403);
    this.sent.push({ node: id, name, image });
    return { path: `/home/pdo/.pdo/extensions/canvas/sends/${name}-${this.sent.length}.png`, node: this.node(id) };
  }
  async harnesses() {
    return this.catalog;
  }
  live(id: string) {
    const socket = new FakeSocket(`live ${id}`);
    this.liveSockets.push(socket);
    return socket;
  }
  events() {
    const socket = new FakeSocket("events");
    this.eventSockets.push(socket);
    return socket;
  }
}
