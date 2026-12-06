/**
 * The "no copy" guard: canvas draws with the core's shared design system
 * (ADR-0091 of the core) without copying its style, as pm and iam do (their
 * `designSystem.guards.test.ts`). Its design is not Acogni's yet (a later
 * story): the guard holds the translation of its styles to the core's tokens.
 *
 *  - No sheet defines the value of a core token: the Tailwind theme names its
 *    roles (`var(--surface-1)`), the core's sheet defines them. Excalidraw's own
 *    variables (`excalidraw.css`) take a core role too.
 *  - The old token names are gone, everywhere: no alias.
 *  - No primitive of the core is copied: they come from `@pdo/extension-ui`.
 *  - Neither a font size in pixels nor a hexadecimal colour in the source.
 *  - No font loaded from a third party.
 *  - Neither the old meaning of `data-theme` nor a copy of the core's theme script.
 */
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { describe, expect, it } from "vitest";

const SRC = import.meta.dirname;
const UI = join(SRC, "..");
const SELF = join(SRC, "designSystem.guards.test.ts");

function walk(dir: string, keep: (path: string) => boolean): string[] {
  return readdirSync(dir).flatMap((entry) => {
    const path = join(dir, entry);
    if (statSync(path).isDirectory()) return walk(path, keep);
    return keep(path) ? [path] : [];
  });
}

/** The sheets of the bundle. */
const SHEETS = readdirSync(UI)
  .filter((f) => f.endsWith(".css"))
  .map((f) => join(UI, f));
/** The types of the shared module, copied as is from the core: out of the check. */
const CORE_TYPES = join(SRC, "pdo-extension-ui.d.ts");
/** The source, tests included, and the sheets. */
const ALL = [...walk(SRC, (p) => /\.(tsx?|css)$/.test(p) && p !== SELF && p !== CORE_TYPES), ...SHEETS];
/** The shipped source, without the tests or their doubles. */
const SOURCE = [
  ...walk(SRC, (p) => /\.tsx?$/.test(p) && !p.includes(".test.") && !p.includes(`${join("src", "test")}`) && p !== CORE_TYPES),
  ...SHEETS,
];
const rel = (f: string) => relative(UI, f);

describe("the core's tokens", () => {
  it("take no value in a sheet of canvas: the theme names their roles", () => {
    const faults = SHEETS.flatMap((f) =>
      [...readFileSync(f, "utf8").matchAll(/(--[\w-]+)\s*:\s*([^;{}]+);/g)]
        // Every one names a role of the core, Excalidraw's forced over its inline colour included.
        .filter(([, , value]) => !/^(var\(--[\w-]+\)|initial)(\s*!important)?$/.test(value.trim()))
        .map(([decl]) => `${rel(f)}: ${decl}`),
    );
    expect(faults).toEqual([]);
  });
});

describe("the Tailwind theme", () => {
  it("puts each role in a namespace of Tailwind, which draws its utilities from it", () => {
    // `--line: var(--line)` outside `--color-*` generates neither `border-line` nor `bg-line`.
    const faults = SHEETS.flatMap((f) => {
      const text = readFileSync(f, "utf8");
      return [...text.matchAll(/@theme[^{]*\{([^}]*)\}/g)].flatMap(([, block]) =>
        [...block.matchAll(/^\s*(--[\w-]+)\s*:/gm)]
          .map(([, name]) => name)
          .filter((name) => !/^--(color|text|radius|font)(-|$)/.test(name))
          .map((name) => `${rel(f)}: ${name}`),
      );
    });
    expect(faults).toEqual([]);
  });
});

/** The old palette (before 0.17): utilities and properties (ADR-0091 of the core: no alias). */
const OLD_NAMES = new RegExp(
  [
    String.raw`(?<![\w-])(?:bg|text|border(?:-[trblxyse])?|ring(?:-offset)?|fill|stroke|outline|from|to|via|divide|shadow|decoration|placeholder|caret|accent)-(?:bg(?:-[0-5])?|fg(?:-[2-5])?|acc(?:-dim|-bg|-border|-hi)?|on-acc(?:-warn)?|edit-tint|edge-selected|tour-dim(?:-soft)?|chart-[a-z-]+|st-(?:stopped|archived|stale|pending|interrupted|paused)|st-[a-z]+-(?:bg|hl|border))(?![\w-])`,
    String.raw`--color-(?:bg-[0-5]|fg(?:-[2-5])?|acc|acc-[\w-]+|on-acc[\w-]*|edit-tint|edge-selected|shadow|tour-dim[\w-]*|chart-[\w-]+|st-(?:stopped|archived|stale|pending|interrupted|paused)|st-[a-z]+-(?:bg|hl|border))(?![\w-])`,
    String.raw`var\(--font-(?:sans|mono)\)`,
    // The roles of shadcn the old theme of canvas defined.
    String.raw`(?<![\w-])(?:bg|text|border|ring)-(?:popover|muted|accent|destructive|foreground|background|card|secondary|input)(?:-foreground)?(?![\w-])`,
  ].join("|"),
  "g",
);

describe("the old token names", () => {
  it("appear nowhere: source, tests, sheets", () => {
    const faults = ALL.flatMap((f) => (readFileSync(f, "utf8").match(OLD_NAMES) ?? []).map((hit) => `${rel(f)}: ${hit}`));
    expect(faults).toEqual([]);
  });
});

/** The primitives of the shared module (docs/reference/extension-ui.md of the core, § Primitives). */
const PRIMITIVES = [
  "Button",
  "IconButton",
  "Kbd",
  "Tooltip",
  "TextInput",
  "TextArea",
  "Field",
  "Select",
  "Segmented",
  "Switch",
  "Checkbox",
  "Popover",
  "Menu",
  "Modal",
  "ConfirmDialog",
  "toast",
  "Tabs",
  "Section",
  "KeyValue",
  "Banner",
  "EmptyState",
  "Chip",
  "StatusIcon",
  "Avatar",
  "AvatarStack",
  "personColor",
];

describe("the core's primitives", () => {
  it("are not copied: no `ui.tsx`, no definition of the same name, no base of the old copy", () => {
    const definition = new RegExp(String.raw`export\s+(?:default\s+)?(?:function|const|class)\s+(${PRIMITIVES.join("|")}|DropdownMenu\w*|ConfirmDeleteModal)\b`, "g");
    const faults = SOURCE.flatMap((f) => {
      const text = readFileSync(f, "utf8");
      return [
        ...[...text.matchAll(definition)].map((m) => `${rel(f)}: ${m[0]}`),
        ...(/from\s+"@base-ui\/react/.test(text) ? [`${rel(f)}: @base-ui/react`] : []),
      ];
    });
    expect(SOURCE.map(rel)).not.toContain("src/ui.tsx");
    expect(faults).toEqual([]);
  });
});

/** A font size in pixels: an inline `fontSize`, `text-[11px]`, `font-size: 11px` in CSS. */
const FONT_SIZE_IN_PIXELS = /\bfontSize\s*[:,}]|(?<![\w-])text-\[[\d.]+(?:px|rem)\]|font-size\s*:\s*[\d.]+(?:px|rem)/;
/** A hexadecimal colour (a ticket number like `#759` is none). */
const HEX = /(?<![\w&/])#([0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3,4})\b/g;

function notTranslated(text: string): boolean {
  if (FONT_SIZE_IN_PIXELS.test(text)) return true;
  return [...text.matchAll(HEX)].some(([, hex]) => /[a-f]/i.test(hex) || hex.length >= 6);
}

/**
 * The colours that are no style, and stay: the default background of a scene
 * (Excalidraw's `viewBackgroundColor`, a datum of the Canvas, drawn the same in
 * both themes); the frame and the name of a node on the image of the scene
 * (Excalidraw elements, drawn light in both themes).
 */
const EXCEPTIONS = ["src/saver.ts", "src/sceneNodes.ts"];

describe("the type scale and the palette in the source", () => {
  it("hold everywhere: sizes of the scale, colours of the roles", () => {
    const faults = SOURCE.filter((f) => notTranslated(readFileSync(f, "utf8"))).map(rel);
    expect(faults.filter((f) => !EXCEPTIONS.includes(f))).toEqual([]);
  });
});

describe("the fonts", () => {
  it("never come from a third party: the core serves them, the bundle Excalidraw's", () => {
    const external = /(?:@import\s+url\(|url\(|href=)\s*["']?(?:https?:)?\/\/|https?:\/\/[^\s"'`)]*(?:fonts\.(?:googleapis|gstatic)\.com|\.(?:woff2?|ttf|otf)\b)/g;
    const faults = SOURCE.flatMap((f) => (readFileSync(f, "utf8").match(external) ?? []).map((hit) => `${rel(f)}: ${hit}`));
    expect(faults).toEqual([]);
  });
});

/**
 * The core's Theme and mode (ADR-0093 of the core, API 0.20): `data-theme` carries
 * the Theme (`acogni`, `classic`), `data-mode` the mode (`dark`, `light`), with no
 * alias of the old meaning. Only the core's theme script (`/shared/theme.js`)
 * reads the browser's preferences and sets these attributes: no copy of its rule.
 */
const OLD_MEANING =
  /\[data-theme=["']?(?:light|dark)\b|data-theme=["'](?:light|dark)\b|getAttribute\(\s*["']data-theme["']\s*\)\s*[!=]==?\s*["'](?:light|dark)\b|setAttribute\(\s*["']data-theme["']\s*,\s*["'](?:light|dark)\b/g;
const THEME_SCRIPT_COPY = /pdo\.ui\.(?:theme|mode)\b|prefers-color-scheme|setAttribute\(\s*["']data-(?:theme|mode)["']/g;

describe("the Theme and the mode", () => {
  it("are never read in the old meaning of `data-theme`", () => {
    const faults = SOURCE.flatMap((f) => (readFileSync(f, "utf8").match(OLD_MEANING) ?? []).map((hit) => `${rel(f)}: ${hit}`));
    expect(faults).toEqual([]);
  });

  it("are set by the core's theme script only: no copy", () => {
    const faults = SOURCE.flatMap((f) => (readFileSync(f, "utf8").match(THEME_SCRIPT_COPY) ?? []).map((hit) => `${rel(f)}: ${hit}`));
    expect(faults).toEqual([]);
  });
});
