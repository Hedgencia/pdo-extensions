// How the client of the API reads a refusal: a person reads its sentence,
// never its technical reason; the rights of a creation, with the sentence of
// a refusal.
import { afterEach, describe, expect, it, vi } from "vitest";
import { ApiError, GENERIC_REFUSAL, httpApi, refusalOf } from "./api";

/** `fetch` answers `status` with `body`. */
function answer(status: number, body: unknown) {
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => new Response(JSON.stringify(body), { status })),
  );
}

afterEach(() => vi.unstubAllGlobals());

describe("the client of the canvas API", () => {
  it("reads a refusal as its sentence, never its technical reason", async () => {
    answer(403, {
      error: "operation_refused",
      message: "operation refused: missing right in prj-1",
      reason: "missing right in prj-1",
      sentence: "You can't edit canvases in Project P. Ask a Maintainer of P.",
    });
    const refused = await httpApi.rename("c1", "x").catch((e: unknown) => e);
    expect(refused).toBeInstanceOf(ApiError);
    expect((refused as ApiError).message).toBe("You can't edit canvases in Project P. Ask a Maintainer of P.");
    expect((refused as ApiError).slug).toBe("operation_refused");
    expect((refused as ApiError).status).toBe(403);
  });

  it("reads a refusal without a sentence as the core's generic one", async () => {
    answer(403, { error: "operation_refused", message: "operation refused: no", reason: "no" });
    await expect(httpApi.rename("c1", "x")).rejects.toThrow(GENERIC_REFUSAL);
  });

  it("reads another error as its message", async () => {
    answer(409, { error: "conflict", message: "canvas `x` is in the trash" });
    await expect(httpApi.rename("c1", "x")).rejects.toThrow("canvas `x` is in the trash");
  });

  it("says why a creation is refused, nothing when it is allowed", async () => {
    answer(200, { create: false, refusals: { create: "You can't edit Canvases. Ask an administrator." } });
    expect(await httpApi.createRefusal(null)).toBe("You can't edit Canvases. Ask an administrator.");
    answer(200, { create: true, refusals: {} });
    expect(await httpApi.createRefusal("p-1")).toBeNull();
  });

  it("gives the sentence of a right refused, the generic one when the daemon gave none", () => {
    const rights = { write: false, trash: true, restore: true, purge: false, open_terminal: true, choose_folder: true };
    expect(refusalOf({ rights: { ...rights, refusals: { write: "You can't edit canvases." } } }, "write")).toBe(
      "You can't edit canvases.",
    );
    expect(refusalOf({ rights }, "purge")).toBe(GENERIC_REFUSAL);
    expect(refusalOf({ rights }, "trash")).toBeUndefined();
  });
});
