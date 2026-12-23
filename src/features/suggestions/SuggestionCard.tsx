import { useEffect, useState } from "react";
import { Download, Eye, Film, Tv } from "lucide-react";

import { commands } from "../../shared/api/client";
import type { SuggestedContentReport, TmdbDetails } from "../../shared/api/types";
import { SelectField } from "./SelectField";
import { isSeries, posterTone } from "./suggestionFilters";

export const STATUSES = [
  {
    id: 1,
    label: "Solicitado",
    fg: "#fbbf24",
    bg: "#2a2110",
    className: "border-yellow-500/40 bg-yellow-500/10 text-yellow-300",
  },
  {
    id: 2,
    label: "Aprobado",
    fg: "#34d399",
    bg: "#0d2a20",
    className: "border-emerald-500/40 bg-emerald-500/10 text-emerald-300",
  },
  {
    id: 3,
    label: "Rechazado",
    fg: "#f87171",
    bg: "#2d1215",
    className: "border-[#e50914]/40 bg-[#e50914]/10 text-red-300",
  },
  {
    id: 4,
    label: "Subido",
    fg: "#60a5fa",
    bg: "#101f33",
    className: "border-sky-500/40 bg-sky-500/10 text-sky-300",
  },
] as const;

interface SuggestionCardProps {
  report: SuggestedContentReport;
  index: number;
  onStatusChange: (report: SuggestedContentReport, statusId: number) => void;
  onReject: (report: SuggestedContentReport) => void;
  onObtain: (report: SuggestedContentReport) => void;
  onOpenDetail: (report: SuggestedContentReport) => void;
}

export function SuggestionCard({
  report,
  index,
  onStatusChange,
  onReject,
  onObtain,
  onOpenDetail,
}: SuggestionCardProps) {
  const [tmdb, setTmdb] = useState<TmdbDetails | null>(null);
  const series = isSeries(report);

  useEffect(() => {
    let alive = true;
    commands
      .getTmdbDetails(report.tmdbId, report.contentTypeName)
      .then((details) => {
        if (alive) setTmdb(details);
      })
      .catch(() => {
        // TMDB is optional enrichment: the card still renders without it.
      });
    return () => {
      alive = false;
    };
  }, [report.tmdbId, report.contentTypeName]);

  const status = STATUSES.find((option) => option.id === report.statusId) ?? STATUSES[0];
  const reportedAt = new Date(report.reportedAt).toLocaleDateString("es-ES", {
    dateStyle: "medium",
  });
  const title = tmdb?.title ?? `TMDB #${report.tmdbId}`;
  const hasRating = !!tmdb && tmdb.rating > 0;
  const meta = [series ? "Serie" : "Película", tmdb?.year, `TMDB #${report.tmdbId}`]
    .filter(Boolean)
    .join(" · ");

  const posterSize = "w-[92px] self-stretch sm:w-[124px]";

  return (
    <article
      className="suggestion-card animate-rise group relative flex flex-wrap gap-4 rounded-2xl border border-[#232735] bg-[#13151d] p-3.5 transition-[transform,translate,scale,border-color] duration-200 ease-[cubic-bezier(0.25,0.46,0.45,0.94)] before:pointer-events-none before:absolute before:inset-0 before:rounded-2xl before:content-[''] before:shadow-[0_16px_40px_rgba(0,0,0,0.45)] before:opacity-0 before:transition-opacity before:duration-300 before:ease-out hover:-translate-y-1 hover:border-[#4a5069] hover:before:opacity-100"
      style={{ animationDelay: `${index * 60}ms` }}
    >
      <div className={`${posterSize} flex-none overflow-hidden rounded-[10px]`}>
        <div className="poster-zoom h-full w-full transition-transform duration-300 ease-out group-hover:scale-[1.05]">
          {tmdb?.posterUrl ? (
            <img
              src={tmdb.posterUrl}
              alt={`Póster de ${title}`}
              className="h-full w-full object-cover"
              loading="lazy"
            />
          ) : (
            <div
              className="flex h-full w-full flex-col justify-between p-2.5 text-white"
              style={{ backgroundColor: posterTone(report.tmdbId) }}
            >
              {series ? (
                <Tv aria-hidden className="h-5 w-5 opacity-80" />
              ) : (
                <Film aria-hidden className="h-5 w-5 opacity-80" />
              )}
              <span className="font-display text-[10px] leading-tight font-bold [overflow-wrap:anywhere]">
                TMDB #{report.tmdbId}
              </span>
            </div>
          )}
        </div>
      </div>

      <div className="flex min-w-0 flex-1 basis-[220px] flex-col gap-2.5">
        <div className="flex items-start justify-between gap-2.5">
          <h2 className="font-display min-w-0 text-lg leading-tight text-[#f3f4f8] [overflow-wrap:anywhere]">
            {title}
          </h2>
          <span
            className={`flex-none text-sm font-bold ${hasRating ? "text-[#fbbf24]" : "text-[#8c93a7]"}`}
            title={hasRating ? "Puntuación en TMDB" : "Sin puntuación en TMDB"}
          >
            ★ {hasRating ? tmdb.rating.toFixed(1) : "N/D"}
          </span>
        </div>

        <div className="text-xs text-[#9aa1b4]">{meta}</div>

        <div className="text-xs text-[#9aa1b4] [overflow-wrap:anywhere]">
          {report.userEmail} · {reportedAt}
        </div>

        {report.message && (
          <p className="line-clamp-2 text-[13px] text-[#c9ceda]">“{report.message}”</p>
        )}

        {report.rejectionReason && (
          <div className="rounded-[10px] border border-[#f87171]/30 bg-[#2d1215] px-3 py-2 text-xs text-[#f87171]">
            Motivo del rechazo: {report.rejectionReason}
          </div>
        )}

        <div className="mt-auto flex flex-wrap items-center gap-2 pt-1">
          <button
            type="button"
            onClick={() => onObtain(report)}
            className="focus-ring inline-flex h-10 flex-1 basis-[150px] items-center justify-center gap-2 rounded-[10px] bg-[#d61a40] text-sm font-semibold text-white transition-[filter,transform] duration-150 hover:brightness-110 active:scale-[0.97]"
          >
            <Download aria-hidden className="h-4 w-4" /> Obtener contenido
          </button>
          <button
            type="button"
            onClick={() => onOpenDetail(report)}
            className="focus-ring inline-flex h-10 items-center justify-center gap-2 rounded-[10px] border border-[#343a50] bg-[#1b1f2c] px-3.5 text-sm font-semibold text-[#f3f4f8] transition-[filter,transform] duration-150 hover:brightness-110 active:scale-[0.97]"
          >
            <Eye aria-hidden className="h-4 w-4" /> Ver detalle
          </button>
          <SelectField
            label={`Estado de ${title}`}
            value={report.statusId}
            onChange={(next) => {
              const statusId = Number(next);
              if (statusId === 3) {
                onReject(report);
              } else {
                onStatusChange(report, statusId);
              }
            }}
            className="h-10 w-full rounded-[10px] font-semibold"
            wrapperClassName="w-full"
            style={{ color: status.fg, backgroundColor: status.bg, borderColor: status.fg }}
            chevronColor={status.fg}
          >
            {STATUSES.map((option) => (
              <option key={option.id} value={option.id}>
                {option.label}
              </option>
            ))}
          </SelectField>
        </div>
      </div>
    </article>
  );
}
