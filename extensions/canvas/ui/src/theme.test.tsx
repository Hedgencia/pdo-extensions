import { act, renderHook } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { useTheme } from "./theme";

const root = document.documentElement;

afterEach(() => {
  root.removeAttribute("data-theme");
  root.removeAttribute("data-mode");
});

describe("the canvas's mode", () => {
  it("is the core's `data-mode`, dark by default, and follows a switch", async () => {
    const { result } = renderHook(() => useTheme());
    expect(result.current).toBe("dark");
    await act(async () => root.setAttribute("data-mode", "light"));
    expect(result.current).toBe("light");
    await act(async () => root.setAttribute("data-mode", "dark"));
    expect(result.current).toBe("dark");
  });

  it("ignores the Theme: `data-theme` names a palette, not a mode", async () => {
    root.setAttribute("data-mode", "dark");
    const { result } = renderHook(() => useTheme());
    await act(async () => root.setAttribute("data-theme", "classic"));
    expect(result.current).toBe("dark");
    // The meaning `data-theme` had before 2.68 is not read.
    await act(async () => root.setAttribute("data-theme", "light"));
    expect(result.current).toBe("dark");
  });
});
