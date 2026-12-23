import type { SuggestedContentReport } from "../../shared/api/types";

export type TypeFilter = "all" | "movie" | "series";
export type SortOrder = "recent" | "old";

/** Palette used for the poster fallback block when TMDB has no artwork. */
export const POSTER_TONES = [
  "#1d4e89",
  "#7a2e5d",
  "#3f4a2c",
  "#9a4d12",
  "#4a4a45",
  "#14616e",
  "#1f5c42",
] as const;

export const isSeries = (report: SuggestedContentReport) =>
  /serie|tv/i.test(report.contentTypeName);

/** Deterministic tone per report so the fallback poster stays stable across renders. */
export const posterTone = (tmdbId: number) =>
  POSTER_TONES[Math.abs(tmdbId) % POSTER_TONES.length];

/** Strips accents so "pelicula" also matches "Película". */
const normalize = (value: string) =>
  value
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .toLowerCase();

interface FilterOptions {
  query: string;
  type: TypeFilter;
}

export function filterReports(
  reports: SuggestedContentReport[],
  { query, type }: FilterOptions,
): SuggestedContentReport[] {
  const q = normalize(query.trim());
  return reports.filter((report) => {
    if (type !== "all" && (type === "series") !== isSeries(report)) return false;
    if (!q) return true;
    const haystack = normalize(
      [
        report.userEmail,
        `#${report.id}`,
        String(report.tmdbId),
        report.message,
        report.contentTypeName,
        report.statusName,
      ].join(" "),
    );
    return haystack.includes(q);
  });
}

const timeOf = (report: SuggestedContentReport) => {
  const time = Date.parse(report.reportedAt);
  return Number.isNaN(time) ? 0 : time;
};

export function sortReports(
  reports: SuggestedContentReport[],
  order: SortOrder,
): SuggestedContentReport[] {
  return [...reports].sort((a, b) =>
    order === "recent"
      ? timeOf(b) - timeOf(a) || b.id - a.id
      : timeOf(a) - timeOf(b) || a.id - b.id,
  );
}
