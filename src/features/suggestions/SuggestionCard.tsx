import { useEffect, useState } from "react";
import { CalendarDays, Film, Mail, Star, Tv } from "lucide-react";

import { commands } from "../../shared/api/client";
import type { SuggestedContentReport, TmdbDetails } from "../../shared/api/types";

export const STATUSES = [
  { id: 1, label: "Solicitado", className: "border-yellow-500/40 bg-yellow-500/10 text-yellow-300" },
  { id: 2, label: "Aprobado", className: "border-emerald-500/40 bg-emerald-500/10 text-emerald-300" },
  { id: 3, label: "Rechazado", className: "border-[#e50914]/40 bg-[#e50914]/10 text-red-300" },
  { id: 4, label: "Subido", className: "border-sky-500/40 bg-sky-500/10 text-sky-300" },
] as const;

interface SuggestionCardProps {
  report: SuggestedContentReport;
  onStatusChange: (report: SuggestedContentReport, statusId: number) => void;
  onReject: (report: SuggestedContentReport) => void;
  onObtain: (report: SuggestedContentReport) => void;
  onOpenDetail: (report: SuggestedContentReport) => void;
}

export function SuggestionCard({
  report,
  onStatusChange,
  onReject,
  onObtain,
  onOpenDetail,
}: SuggestionCardProps) {
  const [tmdb, setTmdb] = useState<TmdbDetails | null>(null);
  const isSeries = /serie|tv/i.test(report.contentTypeName);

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

  const status = STATUSES.find((s) => s.id === report.statusId) ?? STATUSES[0];
  const reportedAt = new Date(report.reportedAt).toLocaleString("es-ES", {
    dateStyle: "medium",
    timeStyle: "short",
  });

  return (
    <article className="flex gap-4 rounded-2xl border border-white/10 bg-white/[0.03] p-4">
      <div className="flex h-[138px] w-[92px] shrink-0 items-center justify-center overflow-hidden rounded-lg bg-white/5">
        {tmdb?.posterUrl ? (
          <img
            src={tmdb.posterUrl}
            alt={`Póster de ${tmdb.title}`}
            className="h-full w-full object-cover"
            loading="lazy"
          />
        ) : isSeries ? (
          <Tv className="h-8 w-8 text-gray-600" />
        ) : (
          <Film className="h-8 w-8 text-gray-600" />
        )}
      </div>

      <div className="min-w-0 flex-1">
        <header className="flex flex-wrap items-start justify-between gap-3">
          <div className="min-w-0">
            <h3 className="truncate text-base font-semibold text-white">
              {tmdb?.title ?? `TMDB #${report.tmdbId}`}
            </h3>
            <div className="mt-1 flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-gray-500">
              <span className="inline-flex items-center gap-1">
                {isSeries ? <Tv className="h-3.5 w-3.5" /> : <Film className="h-3.5 w-3.5" />}
                {report.contentTypeName}
              </span>
              {tmdb && tmdb.rating > 0 && (
                <span className="inline-flex items-center gap-1 text-star">
                  <Star className="h-3.5 w-3.5 fill-current" />
                  {tmdb.rating.toFixed(1)}
                </span>
              )}
              {tmdb?.year && <span>{tmdb.year}</span>}
              <span>TMDB #{report.tmdbId}</span>
              <span>#{report.id}</span>
            </div>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <select
              value={report.statusId}
              onChange={(event) => {
                const next = Number(event.target.value);
                if (next === 3) onReject(report);
                else onStatusChange(report, next);
              }}
              aria-label={`Estado de la sugerencia #${report.id}`}
              className={`rounded-lg border px-2 py-1 text-xs font-medium outline-none ${status.className}`}
            >
              {STATUSES.map((option) => (
                <option key={option.id} value={option.id} className="bg-[#141414] text-white">
                  {option.label}
                </option>
              ))}
            </select>
            <button
              onClick={() => onObtain(report)}
              className="rounded-lg bg-gradient-to-b from-[#e50914] to-[#b5060e] px-3 py-1.5 text-xs font-semibold text-white shadow shadow-[#e50914]/20 hover:brightness-110"
            >
              Obtener contenido
            </button>
            <button
              onClick={() => onOpenDetail(report)}
              className="rounded-lg border border-white/10 px-3 py-1.5 text-xs text-gray-300 hover:bg-white/5"
            >
              Ver detalle
            </button>
          </div>
        </header>

        <p className="mt-2 flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-gray-500">
          <span className="inline-flex items-center gap-1">
            <Mail className="h-3.5 w-3.5" /> {report.userEmail}
          </span>
          <span className="inline-flex items-center gap-1">
            <CalendarDays className="h-3.5 w-3.5" /> {reportedAt}
          </span>
        </p>

        {report.message && (
          <blockquote className="mt-3 border-l-2 border-white/10 pl-3 text-sm italic text-gray-400">
            “{report.message}”
          </blockquote>
        )}

        {report.rejectionReason && (
          <p className="mt-3 rounded-lg border border-[#e50914]/30 bg-[#e50914]/10 px-3 py-2 text-xs text-red-300">
            Motivo del rechazo: {report.rejectionReason}
          </p>
        )}
      </div>
    </article>
  );
}
