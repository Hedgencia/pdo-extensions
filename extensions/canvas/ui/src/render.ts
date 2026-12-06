// The image of a scene (ADR-0011): the browser that saves a new version of the
// scene exports its SVG a moment later and sends it to the daemon, which
// rasterizes it for `pdo ext canvas view` and `export`. One entry point,
// `sceneSaved(version)`, whatever carried the save; one image at a time, the
// last version only. What the image shows besides the scene, the names of
// the nodes, draws it again at the latest version known (`redraw`). Pure,
// outside Excalidraw: the board gives `produce`.

import { nodesAsFrames } from "./sceneNodes";

/** How long after the last save an image is drawn, in ms. */
export const RENDER_DELAY = 1500;

/** The padding around the elements of the image, in canvas units. */
export const IMAGE_PADDING = 10;

/**
 * The elements an image shows, out of the scene's: as they are, but a node of
 * canvas, drawn as a frame bearing its name (`names`, by node id), its
 * terminal being no part of the scene.
 */
export function forImage<T extends { id: string; type: string; link?: string | null }>(
  elements: readonly T[],
  names: ReadonlyMap<string, string> = new Map(),
): readonly T[] {
  return nodesAsFrames(elements as unknown as (T & Record<string, unknown>)[], names);
}

/** A scene as an image is drawn of it. */
export interface SceneSnapshot<E, F> {
  elements: readonly E[];
  files: F;
  background: string;
}

/**
 * The scene to draw: the last one Excalidraw gave (`onChange`), which outlives
 * the board (Excalidraw empties its own scene when it unmounts, and an image
 * drawn then would be blank); else Excalidraw's own while it is mounted
 * (`mounted`, `null` once gone). Its deleted elements left out.
 */
export function sceneToDraw<E extends { isDeleted?: boolean }, F>(
  last: SceneSnapshot<E, F> | null,
  mounted: (() => SceneSnapshot<E, F>) | null,
): SceneSnapshot<E, F> | null {
  const scene = last ?? mounted?.() ?? null;
  return scene && { ...scene, elements: scene.elements.filter((e) => !e.isDeleted) };
}

/** An image of the scene: its SVG and its top left corner in the canvas. */
export interface SceneImage {
  svg: string;
  x: number;
  y: number;
}

export interface RendererOptions {
  /** The image of the scene as it is now; `null`: nothing to draw. */
  produce: () => Promise<SceneImage | null>;
  send: (sceneVersion: number, image: SceneImage) => Promise<unknown>;
  delay?: number;
  onError?: (message: string) => void;
}

/**
 * Where the image of elements whose bounds are `[minX, minY, maxX, maxY]`
 * lies: Excalidraw's export starts `padding` before them. `null` when the
 * bounds are no numbers.
 */
export function imageOrigin(bounds: readonly number[], padding: number): { x: number; y: number } | null {
  const [minX, minY] = bounds;
  if (!Number.isFinite(minX) || !Number.isFinite(minY)) return null;
  return { x: minX - padding, y: minY - padding };
}

export class SceneRenderer {
  private readonly options: RendererOptions;
  private timer: ReturnType<typeof setTimeout> | null = null;
  /** The last version saved, waiting for its image. */
  private wanted: number | null = null;
  /** The last version whose image was sent. */
  private sent = -1;
  /** The latest version of the scene known: what a redraw shows. */
  private latest = -1;
  /** The next image is drawn even for a version already sent. */
  private again = false;
  private running: Promise<void> | null = null;
  private disposed = false;

  constructor(options: RendererOptions) {
    this.options = options;
  }

  /** A new version of the scene was saved: its image is drawn a moment later. */
  sceneSaved(version: number): void {
    this.known(version);
    if (this.disposed || version <= this.sent) return;
    this.wanted = Math.max(version, this.wanted ?? version);
    this.schedule();
  }

  /** The scene is at `version` (loaded, saved by another browser): no image for that. */
  known(version: number): void {
    this.latest = Math.max(this.latest, version);
  }

  /**
   * What the image shows changed outside the scene (a node renamed): drawn
   * again a moment later, at the latest version known, even one already sent.
   */
  redraw(): void {
    if (this.disposed || this.latest < 0) return;
    this.wanted = Math.max(this.latest, this.wanted ?? this.latest);
    this.again = true;
    this.schedule();
  }

  private schedule(): void {
    if (this.timer) clearTimeout(this.timer);
    this.timer = setTimeout(() => {
      this.timer = null;
      void this.run();
    }, this.options.delay ?? RENDER_DELAY);
  }

  /** Draws the image waiting, now. */
  async flush(): Promise<void> {
    if (this.timer) clearTimeout(this.timer);
    this.timer = null;
    await this.run();
  }

  /** No image anymore (the board closes). */
  dispose(): void {
    this.disposed = true;
    if (this.timer) clearTimeout(this.timer);
    this.timer = null;
  }

  private async run(): Promise<void> {
    if (this.running) {
      await this.running;
      return this.run();
    }
    const version = this.wanted;
    if (version === null || (version <= this.sent && !this.again) || this.disposed) return;
    this.wanted = null;
    this.again = false;
    this.running = (async () => {
      try {
        const image = await this.options.produce();
        if (!image || this.disposed) return;
        await this.options.send(version, image);
        this.sent = Math.max(this.sent, version);
      } catch (e) {
        // Drawn again at the next save.
        this.options.onError?.(e instanceof Error ? e.message : String(e));
      }
    })();
    try {
      await this.running;
    } finally {
      this.running = null;
    }
    if (this.wanted !== null && (this.wanted > this.sent || this.again) && !this.timer) await this.run();
  }
}
