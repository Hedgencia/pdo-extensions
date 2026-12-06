#!/usr/bin/env node
// Builds and packages the extensions of this repository.
//
//   node scripts/pack.mjs ui                      bundle each extension's screen
//   node scripts/pack.mjs stage                   dist/<id>/ from target/release/, installable from a file
//   node scripts/pack.mjs collect --target <T>    release/<id>-<T> from target/<T>/release/
//   node scripts/pack.mjs manifests               release/<id>.manifest.json and release/<id>-ui.js
//
// An extension is a folder `extensions/<id>/` with an `extension.json` (see README.md).
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

// The platforms PDO publishes binaries for.
const TARGETS = [
  "x86_64-unknown-linux-gnu",
  "aarch64-unknown-linux-gnu",
  "x86_64-apple-darwin",
  "aarch64-apple-darwin",
];
// The screen is built by Vite in `extensions/<id>/ui/` (`pnpm run build`): its entry is
// `ui/dist/<ui entry>`, `canvas.js` for canvas, and its chunks and fonts are embedded in the
// executable by the crate's build.rs (CANVAS_UI_DIST).
const RELEASE = "release";

const extensions = readdirSync("extensions", { withFileTypes: true })
  .filter((entry) => entry.isDirectory() && existsSync(join("extensions", entry.name, "extension.json")))
  .map((entry) => {
    const dir = join("extensions", entry.name);
    const meta = JSON.parse(readFileSync(join(dir, "extension.json"), "utf8"));
    const cargo = readFileSync(join(dir, "Cargo.toml"), "utf8");
    // The version is the crate's own, or the workspace's (`version.workspace = true`).
    const version =
      /^version\s*=\s*"([^"]+)"/m.exec(cargo)?.[1] ??
      (/^version\.workspace\s*=\s*true/m.test(cargo)
        ? /^version\s*=\s*"([^"]+)"/m.exec(readFileSync("Cargo.toml", "utf8"))?.[1]
        : undefined);
    if (!version) throw new Error(`${dir}/Cargo.toml has no version`);
    return { dir, version, ...meta };
  });

const sha256 = (path) => createHash("sha256").update(readFileSync(path)).digest("hex");
const arg = (name) => {
  const at = process.argv.indexOf(name);
  return at < 0 ? undefined : process.argv[at + 1];
};

const commands = {
  ui() {
    for (const ext of extensions) {
      const ui = join(ext.dir, "ui");
      execFileSync("pnpm", ["install", "--frozen-lockfile"], { cwd: ui, stdio: "inherit" });
      execFileSync("pnpm", ["run", "build"], { cwd: ui, stdio: "inherit" });
      if (!existsSync(join(ui, "dist", ext.ui))) throw new Error(`${ui}/dist/${ext.ui} was not built`);
      console.log(`ui: ${ui}/dist/${ext.ui}`);
    }
  },

  stage() {
    for (const ext of extensions) {
      const out = join("dist", ext.id);
      mkdirSync(out, { recursive: true });
      copyFileSync(join("target/release", ext.bin), join(out, "extension"));
      copyFileSync(join(ext.dir, "ui/dist", ext.ui), join(out, "ui.js"));
      console.log(`stage: ${out}/ (extension, ui.js)`);
    }
  },

  collect() {
    const target = arg("--target");
    if (!TARGETS.includes(target)) throw new Error(`--target must be one of ${TARGETS.join(", ")}`);
    mkdirSync(RELEASE, { recursive: true });
    for (const ext of extensions) {
      copyFileSync(join("target", target, "release", ext.bin), join(RELEASE, `${ext.id}-${target}`));
    }
  },

  manifests() {
    for (const ext of extensions) {
      const executables = {};
      for (const target of TARGETS) {
        const asset = `${ext.id}-${target}`;
        const path = join(RELEASE, asset);
        if (!existsSync(path)) throw new Error(`${path} is missing: every platform must be built`);
        executables[target] = { asset, sha256: sha256(path) };
      }
      const uiAsset = `${ext.id}-ui.js`;
      copyFileSync(join(ext.dir, "ui/dist", ext.ui), join(RELEASE, uiAsset));
      const manifest = {
        format: 1,
        id: ext.id,
        name: ext.name,
        version: ext.version,
        description: ext.description,
        // The Version de contrat the extension is built against, MAJOR.MINOR (a test
        // pins it to the kit's CONTRACT_VERSION).
        contract: ext.contract,
        capabilities: ext.capabilities,
        hooks: ext.hooks,
        readme: ext.readme,
        ui: { asset: uiAsset, sha256: sha256(join(RELEASE, uiAsset)) },
        executables,
      };
      writeFileSync(join(RELEASE, `${ext.id}.manifest.json`), JSON.stringify(manifest, null, 2) + "\n");
      console.log(`manifest: ${RELEASE}/${ext.id}.manifest.json (${ext.id} ${ext.version})`);
    }
  },
};

const command = commands[process.argv[2]];
if (!command) {
  console.error(`usage: node scripts/pack.mjs ${Object.keys(commands).join("|")}`);
  process.exit(2);
}
await command();
