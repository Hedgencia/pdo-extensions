// The entry of the bundle: the core imports this module and renders the page of
// canvas by the component exported under the name the crate declares
// (extensions/canvas/src/adapters/ui.rs): the page of the « Canvas » icon of
// the top bar (`topbar/end`).
import css from "../index.css?inline";
import excalidrawCss from "@excalidraw/excalidraw/index.css?raw";
import { installStyles } from "./styles";

/** Where the bundle is served: `/ext/canvas/ui/`. Through a variable: Vite
 *  would read `new URL("./", import.meta.url)` as an asset to inline. */
const HERE = import.meta.url;
const ASSETS = new URL("./", HERE).href;

// Excalidraw loads its fonts from here, never from a CDN (they are in the
// bundle, `fonts/`). Set before Excalidraw's chunk loads.
(window as Window & { EXCALIDRAW_ASSET_PATH?: string }).EXCALIDRAW_ASSET_PATH = ASSETS;

// Excalidraw's sheet names its UI font relative to itself: here, the bundle.
installStyles("pdo-ext-canvas-excalidraw", excalidrawCss.replace(/url\((["']?)\.\/fonts\//g, `url($1${ASSETS}fonts/`));
installStyles("pdo-ext-canvas-styles", css);

export { default as CanvasPage } from "./CanvasPage";
