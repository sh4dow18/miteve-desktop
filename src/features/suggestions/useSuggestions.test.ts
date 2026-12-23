import { act, renderHook, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { commands } from "../../shared/api/client";
import { useSuggestions } from "./useSuggestions";

vi.mock("../../shared/api/client", () => ({
  commands: {
    getSuggestions: vi.fn(),
    getRejectedSuggestions: vi.fn(),
    updateSuggestionStatus: vi.fn(),
  },
}));

const mocked = vi.mocked(commands);

const emptyPage = { content: [], totalPages: 0, totalElements: 0, number: 0 };

describe("useSuggestions", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mocked.getSuggestions.mockResolvedValue(emptyPage);
    mocked.getRejectedSuggestions.mockResolvedValue(emptyPage);
    mocked.updateSuggestionStatus.mockResolvedValue(undefined);
  });

  it("loads the active tab on mount", async () => {
    const { result } = renderHook(() => useSuggestions());
    await waitFor(() => expect(result.current.loading).toBe(false));
    expect(mocked.getSuggestions).toHaveBeenCalledWith(0, 20);
    expect(result.current.data).toEqual(emptyPage);
  });

  it("switches to the rejected tab and resets the page", async () => {
    const { result } = renderHook(() => useSuggestions());
    await waitFor(() => expect(result.current.loading).toBe(false));
    act(() => result.current.setTab("rejected"));
    await waitFor(() => expect(mocked.getRejectedSuggestions).toHaveBeenCalledWith(0, 20));
    expect(result.current.tab).toBe("rejected");
  });

  it("keeps both tab counters fresh without refetching the loaded tab", async () => {
    mocked.getSuggestions.mockResolvedValue({ content: [], totalPages: 1, totalElements: 5, number: 0 });
    mocked.getRejectedSuggestions.mockResolvedValue({ content: [], totalPages: 1, totalElements: 3, number: 0 });
    const { result } = renderHook(() => useSuggestions());
    await waitFor(() => expect(result.current.counts).toEqual({ active: 5, rejected: 3 }));
    expect(mocked.getSuggestions).toHaveBeenCalledTimes(1);
    expect(mocked.getSuggestions).toHaveBeenCalledWith(0, 20);
    expect(mocked.getRejectedSuggestions).toHaveBeenCalledWith(0, 1);
  });

  it("updates a status and reloads the list", async () => {
    const { result } = renderHook(() => useSuggestions());
    await waitFor(() => expect(result.current.loading).toBe(false));
    await act(() => result.current.updateStatus(7, 2));
    expect(mocked.updateSuggestionStatus).toHaveBeenCalledWith(7, 2, null);
    expect(mocked.getSuggestions).toHaveBeenCalledTimes(2);
  });

  it("exposes a friendly error when the API fails", async () => {
    mocked.getSuggestions.mockRejectedValue("401 Unauthorized");
    const { result } = renderHook(() => useSuggestions());
    await waitFor(() => expect(result.current.error).toBe("Correo o contraseña incorrectos."));
    expect(result.current.loading).toBe(false);
  });
});
