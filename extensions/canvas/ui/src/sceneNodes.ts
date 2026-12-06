// How a Node de canvas shows on the image of the scene (ADR-0011, CAN-5): a
// frame bearing its name, its terminal being no part of the scene. The image
// is drawn light whatever the theme (render.ts): its colours and sizes are
// Excalidraw's data, not styles of the page.
import { nodeIdOf } from "./nodes";

/** Excalidraw's default stroke. */
const STROKE = "#1e1e1e";

/** An Element, as the image takes it. */
type Drawn = Record<string, unknown> & { id: string; type: string; link?: string | null };

/**
 * The elements an image shows, out of the scene's: a node's embeddable (its
 * terminal is no part of the scene) becomes a rectangle with its name inside,
 * at its top left; the rest as they are.
 */
export function nodesAsFrames<T extends Drawn>(elements: readonly T[], names: ReadonlyMap<string, string>): T[] {
  return elements.flatMap((element) => {
    const id = element.type === "embeddable" ? nodeIdOf(element.link) : null;
    if (id === null) return [element];
    const name = names.get(id) ?? "Node";
    const frame = { ...element, type: "rectangle", link: null, strokeColor: STROKE, backgroundColor: "transparent" } as T;
    const label = {
      ...element,
      id: `${element.id}-name`,
      type: "text",
      link: null,
      x: Number(element.x) + 12,
      y: Number(element.y) + 10,
      width: Math.max(10, Number(element.width) - 24),
      height: 25,
      angle: 0,
      strokeColor: STROKE,
      backgroundColor: "transparent",
      text: name,
      originalText: name,
      fontSize: 20,
      fontFamily: 5,
      textAlign: "left",
      verticalAlign: "top",
      containerId: null,
      autoResize: true,
      lineHeight: 1.25,
      boundElements: null,
      groupIds: [],
    } as unknown as T;
    return [frame, label];
  });
}
