import { afterEach, describe, expect, it, vi } from "vitest";

import { withViewTransition } from "./viewTransition";

describe("withViewTransition", () => {
  afterEach(() => {
    delete (document as { startViewTransition?: unknown }).startViewTransition;
  });

  it("runs the update directly when the API is unavailable", () => {
    const update = vi.fn();

    withViewTransition(update);

    expect(update).toHaveBeenCalledTimes(1);
  });

  it("runs the update inside startViewTransition when available", () => {
    const update = vi.fn();
    const startViewTransition = vi.fn((callback: () => void) => callback());
    Object.defineProperty(document, "startViewTransition", {
      value: startViewTransition,
      configurable: true,
    });

    withViewTransition(update);

    expect(startViewTransition).toHaveBeenCalledTimes(1);
    expect(update).toHaveBeenCalledTimes(1);
  });
});
