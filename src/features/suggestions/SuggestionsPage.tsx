import { useMemo, useState } from "react";
import { useNavigate } from "react-router-dom";
import { Clapperboard, Inbox, LogOut } from "lucide-react";
import { toast } from "sonner";

import type { SessionInfo, SuggestedContentReport } from "../../shared/api/types";
import { friendlyError } from "../../shared/lib/errors";
import { withViewTransition } from "../../shared/lib/viewTransition";
import { RejectModal } from "./RejectModal";
import { SuggestionCard } from "./SuggestionCard";
import { SuggestionsToolbar } from "./SuggestionsToolbar";
import {
  filterReports,
  isSeries,
  sortReports,
  type SortOrder,
  type TypeFilter,
} from "./suggestionFilters";
import { useSuggestions } from "./useSuggestions";

interface SuggestionsPageProps {
  session: SessionInfo;
  onLogout: () => void;
}

interface StatCard {
  key: string;
  label: string;
  value: number | undefined;
  color: string;
  hint?: string;
}

const CARDS_GRID = "grid grid-cols-[repeat(auto-fill,minmax(min(100%,430px),1fr))] gap-4";

export function SuggestionsPage({ onLogout }: SuggestionsPageProps) {
  const navigate = useNavigate();
  const { tab, setTab, page, setPage, data, counts, loading, error, reload, updateStatus } =
    useSuggestions();
  const [rejecting, setRejecting] = useState<SuggestedContentReport | null>(null);
  const [query, setQuery] = useState("");
  const [type, setType] = useState<TypeFilter>("all");
  const [sort, setSort] = useState<SortOrder>("recent");

  const changeStatus = async (report: SuggestedContentReport, statusId: number) => {
    try {
      await updateStatus(report.id, statusId);
      toast.success("Estado actualizado.");
    } catch (err) {
      toast.error(friendlyError(err));
    }
  };

  const obtain = (report: SuggestedContentReport) => {
    const params = new URLSearchParams({
      tmdbId: String(report.tmdbId),
      type: report.contentTypeName,
    });
    withViewTransition(() => navigate(`/pipeline/${report.id}?${params.toString()}`));
  };

  const openDetail = (report: SuggestedContentReport) => {
    const params = new URLSearchParams({
      type: report.contentTypeName,
      reportId: String(report.id),
    });
    withViewTransition(() => navigate(`/detail/${report.tmdbId}?${params.toString()}`));
  };

  const visible = useMemo(
    () => sortReports(filterReports(data?.content ?? [], { query, type }), sort),
    [data, query, type, sort],
  );

  const movieCount = data ? data.content.filter((report) => !isSeries(report)).length : undefined;
  const seriesCount = data ? data.content.length - (movieCount ?? 0) : undefined;
  const totalPages = Math.max(data?.totalPages ?? 1, 1);

  const stats: StatCard[] = [
    { key: "active", label: "Activas", value: counts?.active, color: "#fbbf24" },
    { key: "rejected", label: "Rechazadas", value: counts?.rejected, color: "#f87171" },
    {
      key: "movie",
      label: "Películas",
      value: movieCount,
      color: "#60a5fa",
      hint: "en esta página",
    },
    {
      key: "series",
      label: "Series",
      value: seriesCount,
      color: "#c084fc",
      hint: "en esta página",
    },
  ];

  const emptyText =
    (data?.content.length ?? 0) === 0
      ? tab === "rejected"
        ? "Aquí aparecerán las solicitudes que cambies a Rechazado."
        : "No hay sugerencias pendientes."
      : "No hay solicitudes que coincidan con los filtros.";

  return (
    <div className="suggestions-page flex min-h-screen flex-col bg-[#0b0c11] text-sm text-[#f3f4f8]">
      <header className="border-b border-[#232735] px-5 py-5 sm:px-8">
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div className="flex items-center gap-3.5">
            <div className="flex h-11 w-11 flex-none items-center justify-center rounded-xl bg-[#e11d48]">
              <Clapperboard aria-hidden className="h-[22px] w-[22px] text-white" />
            </div>
            <div>
              <h1 className="font-display text-2xl leading-tight text-[#f3f4f8]">
                Sugerencias de Contenido
              </h1>
              <p className="text-sm text-[#9aa1b4]">Gestión paginada de solicitudes de contenido</p>
            </div>
          </div>
          <button
            type="button"
            onClick={onLogout}
            className="focus-ring inline-flex h-11 items-center gap-2 rounded-[10px] border border-[#2c3142] bg-[#151822] px-4 text-[#f3f4f8] transition-colors hover:bg-[#1b1f2c]"
          >
            <LogOut aria-hidden className="h-4 w-4" /> Cerrar sesión
          </button>
        </div>
      </header>

      <main className="flex w-full flex-1 flex-col gap-5 px-5 pt-6 pb-12 sm:px-8">
        <section
          aria-label="Resumen de solicitudes"
          className="grid grid-cols-[repeat(auto-fit,minmax(180px,1fr))] gap-3.5"
        >
          {stats.map(({ key, label, value, color, hint }) => (
            <div
              key={key}
              title={hint ? `${label}: ${hint}` : label}
              className="flex items-center justify-between gap-3 rounded-[14px] border border-[#232735] bg-[#13151d] px-[18px] py-4 text-left"
            >
              <span className="flex min-w-0 items-center gap-2.5 text-[#b4bac9]">
                <span
                  aria-hidden
                  className="h-2.5 w-2.5 flex-none rounded-full"
                  style={{ backgroundColor: color }}
                />
                <span className="truncate">
                  {label}
                  {hint && <span className="sr-only"> ({hint})</span>}
                </span>
              </span>
              <span className="font-display text-3xl leading-none font-bold text-[#f3f4f8]">
                {value ?? "–"}
              </span>
            </div>
          ))}
        </section>

        <SuggestionsToolbar
          tab={tab}
          onTabChange={setTab}
          counts={counts}
          query={query}
          onQueryChange={setQuery}
          type={type}
          onTypeChange={setType}
          sort={sort}
          onSortChange={setSort}
        />

        {error && (
          <div
            role="alert"
            className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-[#d61a40]/40 bg-[#d61a40]/10 px-4 py-3 text-[#fda4af]"
          >
            <span>{error}</span>
            <button
              type="button"
              onClick={() => void reload()}
              className="focus-ring rounded-md font-semibold text-[#f3f4f8] underline underline-offset-2"
            >
              Reintentar
            </button>
          </div>
        )}

        {loading ? (
          <div className={CARDS_GRID} aria-busy="true" aria-label="Cargando sugerencias">
            {Array.from({ length: 4 }, (_, index) => (
              <div
                key={index}
                aria-hidden
                className="flex gap-4 rounded-2xl border border-[#232735] bg-[#13151d] p-3.5"
              >
                <div className="h-[138px] w-[92px] flex-none animate-pulse rounded-[10px] bg-white/5 sm:h-[186px] sm:w-[124px]" />
                <div className="flex min-w-0 flex-1 flex-col gap-3">
                  <div className="h-5 w-2/3 animate-pulse rounded bg-white/5" />
                  <div className="h-4 w-1/2 animate-pulse rounded bg-white/5" />
                  <div className="h-4 w-1/3 animate-pulse rounded bg-white/5" />
                  <div className="h-9 w-full animate-pulse rounded-[10px] bg-white/5" />
                  <div className="mt-auto h-11 w-full animate-pulse rounded-[10px] bg-white/5" />
                </div>
              </div>
            ))}
          </div>
        ) : error && !data ? null : visible.length > 0 ? (
          <div className={CARDS_GRID}>
            {visible.map((report, index) => (
              <SuggestionCard
                key={report.id}
                report={report}
                index={index}
                onStatusChange={(item, statusId) => void changeStatus(item, statusId)}
                onReject={setRejecting}
                onObtain={obtain}
                onOpenDetail={openDetail}
              />
            ))}
          </div>
        ) : (
          <div className="flex flex-col items-center gap-3 rounded-2xl border border-dashed border-[#2c3142] px-6 py-14 text-center text-[#9aa1b4]">
            <Inbox aria-hidden className="h-8 w-8" />
            <p className="max-w-md text-sm">{emptyText}</p>
          </div>
        )}

        <footer className="flex flex-wrap items-center justify-between gap-3 text-[#9aa1b4]">
          <span>
            Página {page + 1} de {totalPages} · {data?.totalElements ?? 0} solicitudes
          </span>
          <nav aria-label="Paginación" className="flex gap-2">
            <button
              type="button"
              onClick={() => setPage(Math.max(page - 1, 0))}
              disabled={page === 0}
              className="focus-ring inline-flex h-11 items-center rounded-[10px] border border-[#2c3142] bg-[#151822] px-4 text-[#f3f4f8] transition-colors hover:bg-[#1b1f2c] disabled:cursor-not-allowed disabled:opacity-40"
            >
              Anterior
            </button>
            <button
              type="button"
              onClick={() => setPage(page + 1)}
              disabled={page + 1 >= totalPages}
              className="focus-ring inline-flex h-11 items-center rounded-[10px] border border-[#2c3142] bg-[#151822] px-4 text-[#f3f4f8] transition-colors hover:bg-[#1b1f2c] disabled:cursor-not-allowed disabled:opacity-40"
            >
              Siguiente
            </button>
          </nav>
        </footer>
      </main>

      <RejectModal
        report={rejecting}
        onClose={() => setRejecting(null)}
        onConfirm={async (reason) => {
          if (!rejecting) return;
          try {
            await updateStatus(rejecting.id, 3, reason);
            toast.success("Sugerencia rechazada.");
            setRejecting(null);
          } catch (err) {
            toast.error(friendlyError(err));
          }
        }}
      />
    </div>
  );
}
