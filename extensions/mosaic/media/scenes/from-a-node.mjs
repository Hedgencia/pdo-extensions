// Scene « From a node » (second row). On a Run's canvas, a running node is
// selected and « Open in Mosaic », in the toolbar of its detail, adds its
// terminal to the mosaic, next to what this browser already keeps there.
//
//   a — the mosaic already holds two terminals: the node's joins as a third (the published one).
//   b — the mosaic holds one: the two end side by side.

import { STORAGE, VIEWPORT, composeMosaic, sleep, terminal, waitForTerminals } from "./_demo.mjs";

async function play(ctx, { kept }) {
  const { page } = ctx;
  const [first, second] = ctx.instance.demo.runs;
  const before = [terminal(first, "implementer"), terminal(first, "tests")].slice(0, kept);
  await composeMosaic(ctx, before);
  await ctx.goto(`/#/runs/${second.id}`);
  const node = page.locator(".react-flow__node").filter({ hasText: "Tests" }).first();
  await node.waitFor({ timeout: 30_000 });
  await sleep(1500);
  await ctx.hold(700);
  await ctx.keep(async () => {
    await ctx.click(node);
    const open = page.getByRole("button", { name: "Open in Mosaic", exact: true });
    await open.waitFor({ timeout: 15_000 });
    await sleep(1400);
    await ctx.click(open);
    await waitForTerminals(page, kept + 1);
  });
  ctx.mark("node-in-mosaic", { before: 0, after: 0 });
  await ctx.moveTo({ x: VIEWPORT.width * 0.5, y: VIEWPORT.height * 0.7 }, { duration: 500 });
  await ctx.hold(2800);
}

export default {
  name: "from-a-node",
  title: "From a node",
  live: [],
  variants: [
    {
      id: "a",
      label: "A node's terminal joins two others",
      viewport: VIEWPORT,
      localStorage: STORAGE,
      markers: ["node-in-mosaic"],
      play: (ctx) => play(ctx, { kept: 2 }),
    },
    {
      id: "b",
      label: "A node's terminal joins one other",
      viewport: VIEWPORT,
      localStorage: STORAGE,
      markers: ["node-in-mosaic"],
      play: (ctx) => play(ctx, { kept: 1 }),
    },
  ],
};
