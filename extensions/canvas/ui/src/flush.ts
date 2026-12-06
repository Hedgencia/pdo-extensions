// The save the open board still has waiting, for whoever needs it done first:
// the page before it moves the open Canvas to the Trash (the daemon takes no
// drawing on a Canvas there).
type Flush = () => Promise<void>;

let current: { canvasId: string; flush: Flush } | null = null;

/** The board of `canvasId` registers its flush; the returned function unregisters it. */
export function registerFlush(canvasId: string, flush: Flush): () => void {
  const entry = { canvasId, flush };
  current = entry;
  return () => {
    if (current === entry) current = null;
  };
}

/** Saves what the board of `canvasId` still has waiting, if it is open. */
export async function flushBoard(canvasId: string): Promise<void> {
  if (current?.canvasId === canvasId) await current.flush();
}
