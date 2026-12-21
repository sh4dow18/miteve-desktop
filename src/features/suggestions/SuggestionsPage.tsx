import { useState } from "react";
import { useNavigate } from "react-router-dom";
import { ChevronLeft, ChevronRight, Inbox, LogOut } from "lucide-react";
import { toast } from "sonner";
import { openUrl } from "@tauri-apps/plugin-opener";

import type { SessionInfo, SuggestedContentReport } from "../../shared/api/types";
import { friendlyError } from "../../shared/lib/errors";
import { useSuggestions } from "./useSuggestions";
import { SuggestionCard } from "./SuggestionCard";
import { RejectModal } from "./RejectModal";

interface SuggestionsPageProps {
  session: SessionInfo;
  onLogout: () => void;
}

export function SuggestionsPage({ session, onLogout }: SuggestionsPageProps) {
  const navigate = useNavigate();
  const { tab, setTab, page, setPage, data, loading, error, reload, updateStatus } =
    useSuggestions();
  const [rejecting, setRejecting] = useState<SuggestedContentReport | null>(null);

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
    navigate(`/pipeline/${report.id}?${params.toString()}`);
  };

  const openDetail = (report: SuggestedContentReport) => {
    const kind = /serie|tv/i.test(report.contentTypeName) ? "tv" : "movie";
    void openUrl(`https://www.themoviedb.org/${kind}/${report.tmdbId}`);
  };

  const totalPages = Math.max(data?.totalPages ?? 1, 1);

  return (
    <div className="flex min-h-screen flex-col bg-background text-white">
      <header className="flex items-center justify-between border-b border-white/10 px-6 py-4">
        <div className="flex items-center gap-3">
          <span className="h-2.5 w-2.5 rounded-full bg-accent" aria-hidden />
          <div>
            <h1 className="text-lg font-semibold leading-tight">Solicitar contenido</h1>
            <p className="text-xs text-gray-500">Sesión de usuario {session.userId}</p>
          </div>
        </div>
        <button
          onClick={onLogout}
          className="inline-flex items-center gap-2 rounded-xl border border-white/10 px-3 py-1.5 text-sm text-gray-300 hover:bg-white/5"
        >
          <LogOut className="h-4 w-4" /> Cerrar sesión
        </button>
      </header>

      <main className="mx-auto w-full max-w-5xl flex-1 px-6 py-6">
        <div className="mb-4 inline-flex rounded-xl border border-white/10 bg-white/[0.03] p-1">
          {(
            [
              ["active", "Activas"],
              ["rejected", "Rechazadas"],
            ] as const
          ).map(([value, label]) => (
            <button
              key={value}
              onClick={() => setTab(value)}
              className={`rounded-lg px-4 py-1.5 text-sm transition ${
                tab === value ? "bg-accent font-semibold text-white" : "text-gray-400 hover:text-white"
              }`}
            >
              {label}
            </button>
          ))}
        </div>

        {error && (
          <div className="mb-4 flex items-center justify-between rounded-xl border border-[#e50914]/30 bg-[#e50914]/10 px-4 py-3 text-sm text-red-300">
            {error}
            <button onClick={() => void reload()} className="font-semibold underline underline-offset-2">
              Reintentar
            </button>
          </div>
        )}

        {loading ? (
          <div className="space-y-4" aria-busy="true">
            {Array.from({ length: 3 }, (_, index) => (
              <div key={index} className="h-[170px] animate-pulse rounded-2xl border border-white/10 bg-white/[0.03]" />
            ))}
          </div>
        ) : data && data.content.length > 0 ? (
          <div className="space-y-4">
            {data.content.map((report) => (
              <SuggestionCard
                key={report.id}
                report={report}
                onStatusChange={(item, statusId) => void changeStatus(item, statusId)}
                onReject={setRejecting}
                onObtain={obtain}
                onOpenDetail={openDetail}
              />
            ))}
          </div>
        ) : (
          <div className="flex flex-col items-center gap-3 rounded-2xl border border-dashed border-white/10 py-16 text-gray-500">
            <Inbox className="h-8 w-8" />
            <p className="text-sm">
              {tab === "active" ? "No hay sugerencias pendientes." : "No hay sugerencias rechazadas."}
            </p>
          </div>
        )}

        <footer className="mt-6 flex items-center justify-between text-xs text-gray-500">
          <span>
            Página {page + 1} de {totalPages} · {data?.totalElements ?? 0} resultados
          </span>
          <div className="flex gap-2">
            <button
              onClick={() => setPage(Math.max(page - 1, 0))}
              disabled={page === 0}
              aria-label="Página anterior"
              className="rounded-lg border border-white/10 p-1.5 hover:bg-white/5 disabled:opacity-40"
            >
              <ChevronLeft className="h-4 w-4" />
            </button>
            <button
              onClick={() => setPage(page + 1)}
              disabled={page + 1 >= totalPages}
              aria-label="Página siguiente"
              className="rounded-lg border border-white/10 p-1.5 hover:bg-white/5 disabled:opacity-40"
            >
              <ChevronRight className="h-4 w-4" />
            </button>
          </div>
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
