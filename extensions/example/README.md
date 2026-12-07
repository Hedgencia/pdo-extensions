# Example

A minimal extension to start from: it counts the events PDO sends it (**one hook**, `on_event`),
answers on **one route** (`/ext/example/hello`) and shows both on **one screen**, **Example** in the
top bar. It builds in this repository's CI against the current kit, and it is **never published**:
`"publish": false` in `extension.json` makes a tag of it fail, so it is absent from the index.

```
extensions/example/
  extension.json     what a publication writes into the index: id, name, hooks, what it adds…
  Cargo.toml         a library (the Extension) and a one-line executable
  build.rs           fails early when the screen is not built
  src/lib.rs         the Extension: manifest, hook, route, screen
  src/main.rs        pdo_extension_kit::run(Example::default())
  ui/                the screen (React, bundled by esbuild into ui/dist/ui.js)
```

## Try it

From the root of the repository:

```sh
make build                              # every extension's screen, then its executable, into dist/<id>/
pdo ext install --file dist/example
pdo ext list                            # example  installed  0.2.0  running
```

**Example** appears in the top bar without a reload. Remove it with `pdo ext remove example` (its
data in `~/.pdo/extensions/example/` is kept).

## Take it out into your own repository

1. Copy the repository's layout: `Cargo.toml` (the workspace), `Cargo.lock`, `Makefile`,
   `package.json`, `scripts/`, `.github/workflows/`, `LICENSE`, and this folder under
   `extensions/<your id>/`. Do not copy the other extensions nor `pdo-index.json` (the workflow
   writes yours). Nothing in the tooling names an extension: it finds them under `extensions/`.
   Run `cargo update --workspace` once and commit `Cargo.lock`: the build runs with `--locked`.
2. **Rename it.** An id is lowercase letters, digits and `-`, starting with a letter or a digit.
   Change it everywhere: `id`, `name` and `bin` in `extension.json`; `name`, `[lib] name` and
   `[[bin]] name` in `Cargo.toml`; the library name in `src/main.rs`; `ID` and `NAME` in
   `src/lib.rs`. `make test` fails if `extension.json` and the code disagree.
3. In `extension.json`, remove `"publish": false`, or set it to `true`: without it your extension
   is published by its tags.
4. In the workspace `Cargo.toml`, keep the kit's `git` and `rev` (or `tag`) as they are: they name
   the PDO the extension is built for.
5. Replace what it does: `Extension` has one method per hook (`authorize`, `on_event`…), `routes`
   for HTTP routes, `ui` for the screens and `cli` for `pdo ext <id> …` verbs. The reference is in
   the PDO repository: `docs/reference/extension-api.md` and `docs/reference/extension-ui.md`.
6. Publish: see [Publish an extension](../../README.md#publish-an-extension) in the repository's
   README, then add your repository as a Source in PDO.
