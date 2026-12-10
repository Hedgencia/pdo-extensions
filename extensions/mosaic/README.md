# Mosaic

Up to **four live terminals side by side**, from any Run: follow several agents at once without
going from node to node. An extension for [PDO](https://github.com/Loulen/prompt-driven-orchestrator),
installed without restarting it.

- **Mosaic** in the top bar opens the page, full window. **Add a terminal** lists every live
  terminal of every live Run (the nodes that are running or waiting for you, and the Managers),
  searched by the Run's name or the node's.
- On a node whose session is up, **Open in Mosaic** (the node's toolbar) adds its terminal; on a
  Run's canvas, **Open the Manager in Mosaic** adds its Manager's.
- Two terminals sit side by side, three in columns, four in a 2×2 grid. Each pane is named
  « Run › node »; its tooltip gives the tmux session.
- The terminals are PDO's own (`SessionTerminal` of `@pdo/extension-ui`): typing, copy and paste,
  the pilot and the spectators work as in a node's panel.
- **✕ on a pane takes it out of the view and stops nothing**: the session keeps running. A pane
  whose session ended says so and offers to remove it.
- A session already shown is **focused**, never opened twice: two panes on one session would
  fight over its size. For the same reason, do not keep a session open in the mosaic and in its
  node's panel in the same browser.
- The composition **belongs to the browser** (`localStorage`): on a shared instance, one person's
  mosaic never shows up for another. It is still there after a reload.

It has no hook and stores nothing on the daemon: the executable declares the screen and serves its
bundle. The screen reads the Runs it may read (`GET /runs`, `GET /runs/<id>`) and follows `/ws` to
know when a pane's session ends.

Not in this version: the completion gestures of a waiting node (Approve) in a pane, and the last
screen of a session that ended. Open the node from its pane (↗) for both.

## Install

```sh
pdo ext source add Loulen/pdo-extensions      # once
pdo ext install mosaic --accept-capabilities
```

Or in PDO: Marketplace › Mosaic › Install. It runs on PDO 2.122 and later (Extension API 1.0).

## Develop

```
extensions/mosaic/
  extension.json     what a publication writes into the index
  src/lib.rs         the Extension: manifest, the routes of the bundle and the icon, the screen
  ui/src/model/      the pane rules and the list of live terminals, free of React, with their tests
  ui/src/            the page, the picker, the commands of the two actions
```

From the root of the repository: `make build`, then `pdo ext install --file dist/mosaic`.
`make test` runs the model's tests and the crate's; `make lint` the typecheck, rustfmt and clippy.
