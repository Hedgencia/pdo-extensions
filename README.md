# pdo-canvas

The **Canvas** extension for [PDO](https://github.com/Loulen/prompt-driven-orchestrator): infinite
[Excalidraw](https://github.com/excalidraw/excalidraw) canvases to draw, write and keep diagrams,
notes and lists next to your agents. Apache-2.0.

A Canvas belongs to at most one PDO Project (or none) and follows that Project's rights. The daemon
stores the scene Element by Element and nothing calls an external service.

- **A full-window page**, opened by the Canvas icon of the top bar: a sidebar of Canvases grouped by
  Project, a Trash, and Excalidraw 0.18 (export, import of `.excalidraw`, Mermaid, images).
- **Live collaboration**: each open Canvas holds a WebSocket with the daemon; what one person saves
  reaches the others within a second, reconciled Element by Element (highest version, then lowest
  nonce). Pointers, selections and avatars follow. A Reader follows in view mode.
- **Canvas nodes**: an Agent or a Terminal drawn on the Canvas. Each is a hosted session of PDO,
  outside any Run, with its own detail drawer.
- **The Image of a Canvas**: `pdo ext canvas view` gives a PNG of the whole Canvas or of a zone,
  which is also how an agent sees its Canvas (a session preamble tells it how).
- **A CLI**, `pdo ext canvas` ([`docs/cli.md`](extensions/canvas/docs/cli.md)), and an HTTP API
  ([`docs/api-v1.md`](extensions/canvas/docs/api-v1.md)).

Design decisions: [`docs/adr/`](docs/adr/).

## Install it on a PDO

Canvas is an **installed extension**: a process the PDO daemon starts and watches, installed from
this repository, without restarting PDO.

1. In the Marketplace, add this repository as a Source (`Loulen/pdo-canvas`), or from the command
   line: `pdo ext source add Loulen/pdo-canvas`.
2. Install `canvas`: the Marketplace lists its Capabilities (the powers it declares) and asks for
   a confirmation; or `pdo ext install canvas --accept-capabilities`.

From a folder, for a build you made yourself: `make build` then `pdo ext install --file dist/canvas`.

### Your boards are kept

The data lives in `~/.pdo/extensions/canvas/` (`canvas.db`, `views/`, the images sent to nodes), and
that is the same folder the extension used when a Distribution compiled it in: installing it on an
instance that had it compiled finds the boards, views and files, with no migration. Removing the
extension keeps this folder.

### Compile it into a Distribution instead

The crate is a library plus a one-line executable, so a Distribution that builds its own PDO can
still compile it in (this is also the way back from an installed canvas):

```toml
# Cargo.toml of the Distribution
pdo-ext-canvas = { git = "https://github.com/Loulen/pdo-canvas", tag = "v0.1.0" }
```

```rust
// its extension list
pdo_ext_canvas::Canvas::new()
```

The crate embeds its screen. A `cargo` build from a git dependency has no `node_modules`: build the
screen once (`make ui`) and point `CANVAS_UI_DIST` at the absolute path of
`extensions/canvas/ui/dist`. Remove the installed canvas first (an id cannot be both compiled and
installed): `pdo ext remove canvas`. The data folder is the same.

## Rights

The Resource `canvas/canvas` joins the catalogue of rights. A Canvas of a Project follows the User's
Role in that Project; one without a Project, their instance Role. Without an extension of rights,
everything is allowed.

| Right | What it allows |
|---|---|
| Read | see and open a Canvas (view mode for a Reader), `view`, `export` |
| Write | create, draw, rename, attach, move to the Trash, restore; place, start, terminate and relaunch Agent nodes in the default folder |
| Delete | delete for good from the Trash |

A second Resource, `canvas/machine`, carries two named actions: `open_terminal` (a Terminal node, a
shell on the daemon's machine) and `choose_folder` (a folder other than the default one).

## What it declares

`extensions/canvas/extension.json` is what a Release publishes: the capabilities shown before an
install, the hooks (`on_event`, `session_env`, `session_preamble`: no other is called) and the
Version de contrat the extension is built for (Extension API 1.0). A test
(`extensions/canvas/tests/release.rs`) keeps it equal to what the code does.

## Develop

Node.js 22+, pnpm 10, Rust.

```sh
make lint    # typecheck of the screen, rustfmt, clippy
make test    # vitest of the screen, then the crate's tests
make build   # the screen, the executable, dist/canvas/
```

### The screen

Excalidraw 0.18 has no API to add a tool to its toolbar: the Agent and Terminal tools are rendered
in a slot placed after the eraser, and placed again when Excalidraw rebuilds its toolbar
(`NodeTools.tsx`). Excalidraw draws a link icon on every embeddable: the build removes it from the
nodes (`vite.config.ts`, `noLinkIconOnNodes`) and fails when `renderLinkIcon` changes shape after an
Excalidraw upgrade.

`build.rs` embeds the built screen: `canvas.js` (React and `@pdo/extension-ui` come from PDO's
import map), its chunks loaded on demand (`chunks/`) and Excalidraw's fonts (`fonts/`). Two sources,
the first that applies wins:

- `CANVAS_UI_DIST=<absolute path>`: an already built bundle (the `dist/` of `pnpm run build`);
- else `pnpm run build` in `extensions/canvas/ui/`, after `pnpm install --frozen-lockfile`.

## Publish a Release

Raise `version` in `Cargo.toml` (`[workspace.package]`), commit, then `git tag v<version> && git push
origin v<version>`. The `release` workflow builds the four platforms PDO runs on and attaches
`canvas.manifest.json`, `canvas-ui.js` and one executable per platform to the Release. The layout is
the one of the [template repository](https://github.com/Loulen/pdo-extension-template).

## Attributions

- [Excalidraw](https://github.com/excalidraw/excalidraw) 0.18: MIT.
- Excalidraw's fonts, served by the daemon and embedded to rasterize the Image: Excalifont, Virgil,
  Nunito, Lilita One, Cascadia Code, Liberation Sans and Assistant under the SIL Open Font License
  1.1; Comic Shanns under MIT. The daemon decodes them from WOFF2 to TrueType without modifying
  them.
- SVG to PNG: [`resvg`](https://github.com/linebender/resvg) (Apache-2.0 or MIT); WOFF2 decoding:
  [`wuff`](https://github.com/nicoburns/wuff) (MIT).
