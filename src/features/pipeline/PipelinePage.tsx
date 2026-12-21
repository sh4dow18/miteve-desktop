import { useEffect, useRef, useState } from "react";
import { useNavigate, useParams, useSearchParams } from "react-router-dom";
import {
  ArrowLeft,
  CheckCircle2,
  Circle,
  CircleDashed,
  Loader2,
  Play,
  SkipForward,
  Square,
  XCircle,
} from "lucide-react";
import { listen } from "@tauri-apps/api/event";
import { toast } from "sonner";

import { commands } from "../../shared/api/client";
import type {
  PipelineJob,
  PipelineStep,
  PipelineStepStatus,
} from "../../shared/api/pipeline";
import type { SuggestedContentReport, TmdbDetails } from "../../shared/api/types";
import { friendlyError } from "../../shared/lib/errors";

const STEP_LABELS: Record<PipelineStep, string> = {
  scrape: "Buscar fuente",
  download: "Descargar",
  decompress: "Descomprimir",
  transcode1080: "Transcodificar 1080p",
  transcode360: "Transcodificar 360p",
  packageDash: "Empaquetar DASH",
  verify: "Verificar",
  upload: "Subir",
  register: "Registrar",
};

const STATUS_STYLES: Record<PipelineStepStatus, { className: string; label: string }> = {
  idle: { className: "border-white/10 text-gray-500", label: "Pendiente" },
  running: { className: "border-amber-500/40 text-amber-300", label: "En curso" },
  success: { className: "border-emerald-500/40 text-emerald-300", label: "Listo" },
  error: { className: "border-[#e50914]/50 text-red-300", label: "Error" },
  skipped: { className: "border-sky-500/40 text-sky-300", label: "Omitido" },
};

function StepIcon({ status }: { status: PipelineStepStatus }) {
  switch (status) {
    case "running":
      return <Loader2 className="h-4 w-4 animate-spin" />;
    case "success":
      return <CheckCircle2 className="h-4 w-4" />;
    case "error":
      return <XCircle className="h-4 w-4" />;
    case "skipped":
      return <SkipForward className="h-4 w-4" />;
    default:
      return <CircleDashed className="h-4 w-4" />;
  }
}

export function PipelinePage() {
  const { reportId } = useParams();
  const id = Number(reportId);
  const [searchParams] = useSearchParams();
  const navigate = useNavigate();

  const tmdbId = Number(searchParams.get("tmdbId") ?? 0);
  const contentType = searchParams.get("type") ?? "";

  const [suggestion, setSuggestion] = useState<SuggestedContentReport | null>(null);
  const [tmdb, setTmdb] = useState<TmdbDetails | null>(null);
  const [customTitle, setCustomTitle] = useState("");
  const [season, setSeason] = useState("");
  const [episode, setEpisode] = useState("");
  const [job, setJob] = useState<PipelineJob | null>(null);
  const [starting, setStarting] = useState(false);
  const logsRef = useRef<HTMLPreElement>(null);

  const isSeries = /serie|tv/i.test(contentType);

  useEffect(() => {
    let alive = true;
    commands
      .getSuggestion(id)
      .then((report) => {
        if (alive) setSuggestion(report);
      })
      .catch((err) => toast.error(friendlyError(err)));
    if (tmdbId) {
      commands
        .getTmdbDetails(tmdbId, contentType)
        .then((details) => {
          if (alive) setTmdb(details);
        })
        .catch(() => {});
    }
    return () => {
      alive = false;
    };
  }, [id, tmdbId, contentType]);

  useEffect(() => {
    let unlistenProgress: (() => void) | undefined;
    let unlistenDone: (() => void) | undefined;
    let disposed = false;
    const apply = (next: PipelineJob) => {
      if (next.reportId === id) setJob(next);
    };
    void listen<PipelineJob>("pipeline://progress", (event) => apply(event.payload)).then((fn) => {
      if (disposed) fn();
      else unlistenProgress = fn;
    });
    void listen<PipelineJob>("pipeline://done", (event) => apply(event.payload)).then((fn) => {
      if (disposed) fn();
      else unlistenDone = fn;
    });
    return () => {
      disposed = true;
      unlistenProgress?.();
      unlistenDone?.();
    };
  }, [id]);

  useEffect(() => {
    if (logsRef.current) logsRef.current.scrollTop = logsRef.current.scrollHeight;
  }, [job?.logs.length]);

  const start = async () => {
    setStarting(true);
    try {
      const jobId = await commands.startPipeline({
        reportId: id,
        tmdbId,
        title: tmdb?.title ?? suggestion?.contentTypeName ?? `TMDB #${tmdbId}`,
        contentType,
        year: tmdb?.year ?? null,
        season: isSeries && season ? Number(season) : null,
        episode: isSeries && episode ? Number(episode) : null,
        customTitle: customTitle.trim() || null,
      });
      const started = await commands.getJob(jobId);
      if (started) setJob(started);
    } catch (err) {
      toast.error(friendlyError(err));
    } finally {
      setStarting(false);
    }
  };

  const cancel = async () => {
    if (!job) return;
    try {
      await commands.cancelJob(job.id);
      toast.info("Cancelación solicitada: el job se detiene al terminar el paso actual.");
    } catch (err) {
      toast.error(friendlyError(err));
    }
  };

  const running = job?.status === "running";

  return (
    <div className="min-h-screen bg-background px-6 py-6 text-white">
      <div className="mx-auto max-w-4xl">
        <button
          onClick={() => navigate(-1)}
          className="inline-flex items-center gap-2 text-sm text-gray-400 hover:text-white"
        >
          <ArrowLeft className="h-4 w-4" /> Volver
        </button>

        <header className="mt-5 flex flex-wrap items-end justify-between gap-4">
          <div>
            <h1 className="text-xl font-semibold">{tmdb?.title ?? `Sugerencia #${id}`}</h1>
            <p className="mt-1 text-xs text-gray-500">
              TMDB #{tmdbId} · {contentType || "tipo desconocido"}
              {tmdb?.year ? ` · ${tmdb.year}` : ""}
            </p>
          </div>
          {running ? (
            <button
              onClick={() => void cancel()}
              className="inline-flex items-center gap-2 rounded-xl border border-white/10 px-4 py-2 text-sm text-gray-300 hover:bg-white/5"
            >
              <Square className="h-3.5 w-3.5" /> Cancelar
            </button>
          ) : (
            <button
              onClick={() => void start()}
              disabled={starting || !tmdbId}
              className="inline-flex items-center gap-2 rounded-xl bg-gradient-to-b from-[#e50914] to-[#b5060e] px-4 py-2 text-sm font-semibold text-white shadow-lg shadow-[#e50914]/20 disabled:opacity-50"
            >
              {starting ? <Loader2 className="h-4 w-4 animate-spin" /> : <Play className="h-4 w-4" />}
              Iniciar pipeline
            </button>
          )}
        </header>

        <section className="mt-5 grid gap-3 rounded-2xl border border-white/10 bg-white/[0.03] p-4 sm:grid-cols-3">
          <label className="flex flex-col gap-1 text-xs text-gray-400">
            Título personalizado
            <input
              value={customTitle}
              onChange={(event) => setCustomTitle(event.target.value)}
              placeholder={tmdb?.title ?? "Título en TMDB"}
              className="rounded-lg border border-white/10 bg-white/5 px-3 py-2 text-sm text-white outline-none focus:border-[#e50914]/60"
            />
          </label>
          <label className="flex flex-col gap-1 text-xs text-gray-400">
            Temporada
            <input
              value={season}
              onChange={(event) => setSeason(event.target.value)}
              disabled={!isSeries}
              inputMode="numeric"
              placeholder={isSeries ? "1" : "Solo series"}
              className="rounded-lg border border-white/10 bg-white/5 px-3 py-2 text-sm text-white outline-none focus:border-[#e50914]/60 disabled:opacity-40"
            />
          </label>
          <label className="flex flex-col gap-1 text-xs text-gray-400">
            Episodio
            <input
              value={episode}
              onChange={(event) => setEpisode(event.target.value)}
              disabled={!isSeries}
              inputMode="numeric"
              placeholder={isSeries ? "1" : "Solo series"}
              className="rounded-lg border border-white/10 bg-white/5 px-3 py-2 text-sm text-white outline-none focus:border-[#e50914]/60 disabled:opacity-40"
            />
          </label>
        </section>

        <section className="mt-5 space-y-2" aria-live="polite">
          {(job?.steps ?? []).map((stepState) => {
            const style = STATUS_STYLES[stepState.status];
            return (
              <div
                key={stepState.step}
                className={`flex items-center justify-between gap-3 rounded-xl border bg-white/[0.02] px-4 py-2.5 ${style.className}`}
              >
                <span className="flex items-center gap-2 text-sm">
                  <StepIcon status={stepState.status} />
                  {STEP_LABELS[stepState.step]}
                </span>
                <span className="truncate text-xs opacity-80">
                  {stepState.message ?? style.label}
                </span>
              </div>
            );
          })}
          {!job && (
            <p className="flex items-center gap-2 rounded-xl border border-dashed border-white/10 px-4 py-8 text-sm text-gray-500">
              <Circle className="h-4 w-4" /> Aún no hay un job en esta sesión. Inicia el pipeline para ver el progreso.
            </p>
          )}
        </section>

        <section className="mt-5">
          <h2 className="mb-2 text-xs uppercase tracking-widest text-gray-500">Registro</h2>
          <pre
            ref={logsRef}
            className="h-56 overflow-auto rounded-xl border border-white/10 bg-black/40 p-3 text-xs leading-5 text-gray-400"
          >
            {job?.logs.length ? job.logs.join("\n") : "Sin actividad todavía."}
          </pre>
          {job?.workdir && (
            <p className="mt-2 break-all text-xs text-gray-600">Carpeta de trabajo: {job.workdir}</p>
          )}
        </section>
      </div>
    </div>
  );
}
