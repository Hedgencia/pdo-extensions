// `react-dom` as the core shares it (`/shared/react-dom.js` of its import map:
// `createPortal`, `flushSync`, `version` and the default export), plus
// `unstable_batchedUpdates`, which Excalidraw imports by name: React 18+
// batches every update, so it only runs its callback.
import ReactDOM, { createPortal, flushSync, version } from "react-dom";

type Batched = <A, R>(fn: (a: A) => R, a: A) => R;

export { createPortal, flushSync, version };
export const unstable_batchedUpdates: Batched =
  (ReactDOM as unknown as { unstable_batchedUpdates?: Batched }).unstable_batchedUpdates ?? ((fn, a) => fn(a));
export default ReactDOM;
