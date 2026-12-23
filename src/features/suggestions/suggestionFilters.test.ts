import { describe, expect, it } from "vitest";

import type { SuggestedContentReport } from "../../shared/api/types";
import {
  POSTER_TONES,
  filterReports,
  isSeries,
  posterTone,
  sortReports,
} from "./suggestionFilters";

const report = (overrides: Partial<SuggestedContentReport> = {}): SuggestedContentReport => ({
  id: 1,
  message: "",
  reportedAt: "2026-12-23T08:52:00Z",
  userId: 1,
  userEmail: "ramses@ejemplo.com",
  statusId: 1,
  statusName: "Solicitado",
  tmdbId: 9016,
  contentTypeName: "Película",
  rejectionReason: null,
  ...overrides,
});

describe("suggestionFilters", () => {
  it("detects series from the content type name", () => {
    expect(isSeries(report({ contentTypeName: "Serie" }))).toBe(true);
    expect(isSeries(report({ contentTypeName: "TV" }))).toBe(true);
    expect(isSeries(report({ contentTypeName: "Película" }))).toBe(false);
  });

  it("returns a deterministic poster tone from the palette", () => {
    expect(posterTone(9016)).toBe(posterTone(9016));
    expect(POSTER_TONES).toContain(posterTone(9016));
  });

  it("filters by type", () => {
    const movie = report({ id: 1, contentTypeName: "Película" });
    const series = report({ id: 2, contentTypeName: "Serie" });
    expect(filterReports([movie, series], { query: "", type: "movie" })).toEqual([movie]);
    expect(filterReports([movie, series], { query: "", type: "series" })).toEqual([series]);
    expect(filterReports([movie, series], { query: "", type: "all" })).toHaveLength(2);
  });

  it("searches email, #id, tmdb id, message and type", () => {
    const rows = [
      report({ id: 12, userEmail: "lucho@ejemplo.com", tmdbId: 1170608, message: "Duna" }),
      report({ id: 34, userEmail: "ana@ejemplo.com", tmdbId: 73223, contentTypeName: "Serie" }),
    ];
    const find = (query: string) => filterReports(rows, { query, type: "all" }).map((r) => r.id);
    expect(find("lucho")).toEqual([12]);
    expect(find("#34")).toEqual([34]);
    expect(find("1170608")).toEqual([12]);
    expect(find("duna")).toEqual([12]);
    expect(find("serie")).toEqual([34]);
    expect(find("pelicula")).toEqual([12]);
    expect(find("")).toEqual([12, 34]);
  });

  it("sorts by report date in both directions", () => {
    const older = report({ id: 1, reportedAt: "2026-01-01T00:00:00Z" });
    const newer = report({ id: 2, reportedAt: "2026-12-01T00:00:00Z" });
    expect(sortReports([older, newer], "recent").map((r) => r.id)).toEqual([2, 1]);
    expect(sortReports([older, newer], "old").map((r) => r.id)).toEqual([1, 2]);
  });
});
