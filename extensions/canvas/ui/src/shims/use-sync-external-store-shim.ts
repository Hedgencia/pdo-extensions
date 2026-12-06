// `use-sync-external-store/shim`, as ESM (pm's shim). The original package is
// CommonJS and does `require("react")`: once React is external (shared by the
// core's import map), that `require` does not exist in the browser. React 19
// has the hook. Its default export too: zustand imports the module whole.
import { useSyncExternalStore } from "react";

export { useSyncExternalStore };
export default { useSyncExternalStore };
