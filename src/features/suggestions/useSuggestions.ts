import { useCallback, useEffect, useRef, useState } from "react";

import { commands } from "../../shared/api/client";
import type { PageResponse, SuggestedContentReport } from "../../shared/api/types";
import { friendlyError } from "../../shared/lib/errors";

export type SuggestionTab = "active" | "rejected";

export const PAGE_SIZE = 20;

export function useSuggestions() {
  const [tab, setTabState] = useState<SuggestionTab>("active");
  const [page, setPage] = useState(0);
  const [data, setData] = useState<PageResponse<SuggestedContentReport> | null>(null);
  const [counts, setCounts] = useState<{ active: number; rejected: number } | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const requestId = useRef(0);

  const refreshCounts = useCallback(
    async (currentTab: SuggestionTab, currentTotal: number, id: number) => {
      try {
        const other =
          currentTab === "active"
            ? await commands.getRejectedSuggestions(0, 1)
            : await commands.getSuggestions(0, 1);
        if (id !== requestId.current) return;
        setCounts(
          currentTab === "active"
            ? { active: currentTotal, rejected: other.totalElements }
            : { active: other.totalElements, rejected: currentTotal },
        );
      } catch {
        // Counters are cosmetic: a failed fetch just hides them.
      }
    },
    [],
  );

  const load = useCallback(async () => {
    const id = ++requestId.current;
    setLoading(true);
    setError(null);
    try {
      const result =
        tab === "active"
          ? await commands.getSuggestions(page, PAGE_SIZE)
          : await commands.getRejectedSuggestions(page, PAGE_SIZE);
      if (id === requestId.current) {
        setData(result);
        void refreshCounts(tab, result.totalElements, id);
      }
    } catch (err) {
      if (id === requestId.current) setError(friendlyError(err));
    } finally {
      if (id === requestId.current) setLoading(false);
    }
  }, [tab, page, refreshCounts]);

  useEffect(() => {
    void load();
  }, [load]);

  const setTab = (next: SuggestionTab) => {
    setTabState(next);
    setPage(0);
  };

  const updateStatus = async (id: number, statusId: number, rejectionReason?: string | null) => {
    await commands.updateSuggestionStatus(id, statusId, rejectionReason ?? null);
    await load();
  };

  return {
    tab,
    setTab,
    page,
    setPage,
    data,
    counts,
    loading,
    error,
    reload: load,
    updateStatus,
  };
}
