import { useEffect, useMemo, useRef, useState } from "react";
import { useNavigate, useParams, useSearchParams } from "react-router-dom";
import { listen } from "@tauri-apps/api/event";
import { openUrl } from "@tauri-apps/plugin-opener";
import { toast } from "sonner";
import { withViewTransition } from "../../shared/lib/viewTransition";
import {
  ArrowLeft,
  ArrowRight,
  CalendarDays,
  CheckCircle2,
  Clock,
  Database,
  Download,
  FileArchive,
  Film,
  Loader2,
  Mail,
  Play,
  RefreshCw,
  RotateCw,
  Settings2,
  Square,
  Tv,
  UploadCloud,
  XCircle,
} from "lucide-react";

import { commands } from "../../shared/api/client";
import type { PipelineJob, PipelineStep, PipelineStepStatus, WorkFileStatus } from "../../shared/api/pipeline";
import type { AppConfig, SuggestedContentReport, TmdbDetails } from "../../shared/api/types";
import { friendlyError } from "../../shared/lib/errors";
import { STATUSES } from "../suggestions/SuggestionCard";

interface Group {
  key: string;
  title: string;
  description: string;
  note: string;
  icon: typeof Download;
  tone: string;
  steps: PipelineStep[];
}

const GROUPS: Group[] = [
  {
    key: "download",
    title: "Descargar Contenido",
    description: "Descarga el contenido original desde la fuente externa.",
    note: "Busca en lamovie y descarga el archivo localmente (sin pasar por la API).",
    icon: Download,
    tone: "bg-blue-600",
    steps: ["scrape", "download"],
  },
  {
    key: "decompress",
    title: "Descomprimir Archivos",
    description: "Extrae archivos .rar en la carpeta de descarga (unrar x -pcc -o+).",
    note: "Si unrar no está disponible, usa 7z como respaldo.",
    icon: FileArchive,
    tone: "bg-orange-500",
    steps: ["decompress"],
  },
  {
    key: "register",
    title: "Registrar Contenido",
    description: "Registra el contenido en BD como Próximamente (comingSoon=true), solo contenido.",
    note: "También aprueba la solicitud y agrega los episodios al finalizar.",
    icon: Database,
    tone: "bg-emerald-500",
    steps: ["register"],
  },
  {
    key: "transform",
    title: "Transformar Contenido",
    description: "Transcodifica u optimiza el contenido para streaming.",
    note: "3 transformaciones por archivo (1080p AV1 → 360p → DASH/HLS).",
    icon: Settings2,
    tone: "bg-purple-500",
    steps: ["transcode1080", "transcode360", "packageDash"],
  },
  {
    key: "upload",
    title: "Subir Contenido",
    description: "Sube el contenido procesado al almacenamiento.",
    note: "Solo carpetas DASH · copia por SSH/SCP a la ruta remota.",
    icon: UploadCloud,
    tone: "bg-cyan-500",
    steps: ["verify", "upload"],
  },
  {
    key: "update",
    title: "Actualizar Contenido",
    description: "Quita Próximamente y registra/actualiza capítulos (serie) o solo actualiza película.",
    note: "Se ejecuta después de la subida.",
    icon: RotateCw,
    tone: "bg-emerald-500",
    steps: ["update"],
  },
];

const BADGES: Record<PipelineStepStatus, { label: string; className: string }> = {
  idle: { label: "PENDIENTE", className: "border-white/10 text-gray-500" },
  running: { label: "EN CURSO", className: "border-amber-500/40 text-amber-300" },
  success: { label: "COMPLETADO", className: "border-emerald-500/40 text-emerald-300" },
  error: { label: "ERROR", className: "border-[#e50914]/50 text-red-300" },
  skipped: { label: "OMITIDO", className: "border-sky-500/40 text-sky-300" },
};

const TOTAL_STEPS = 10;

function groupStatus(job: PipelineJob | null, steps: PipelineStep[]): PipelineStepStatus {
  if (!job) return "idle";
  const states = steps.map(
    (step) => job.steps.find((state) => state.step === step)?.status ?? "idle",
  );
  if (states.includes("error")) return "error";
  if (states.includes("running")) return "running";
  if (states.every((state) => state === "success" || state === "skipped")) return "success";
  if (states.some((state) => state === "success" || state === "skipped")) return "running";
  return "idle";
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
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [customTitle, setCustomTitle] = useState("");
  const [slugPreview, setSlugPreview] = useState("");
  const [rarCheck, setRarCheck] = useState<{ checking: boolean; results: WorkFileStatus[] }>({
    checking: false,
    results: [],
  });
  const [season, setSeason] = useState("1");
  const [episode, setEpisode] = useState("1");
  const [seasonEnd, setSeasonEnd] = useState("1");
  const [episodeEnd, setEpisodeEnd] = useState("1");
  const [audioTrack, setAudioTrack] = useState("0");
  const [subtitleTrack, setSubtitleTrack] = useState("0");
  const chainRef = useRef({ cancelled: false });
  const activeJobId = useRef<string | null>(null);
  const [extraCheck, setExtraCheck] = useState<{ kind: "mp4" | "transform" | "upload" | null; checking: boolean; results: WorkFileStatus[] }>({ kind: null, checking: false, results: [] });
  const [chainInfo, setChainInfo] = useState<{ index: number; total: number } | null>(null);
  const [downloadItems, setDownloadItems] = useState<
    Array<{
      season: number;
      episode: number;
      status: "pending" | "running" | "success" | "error";
      message?: string;
    }>
  >([]);
  const [job, setJob] = useState<PipelineJob | null>(null);
  const [starting, setStarting] = useState(false);
  const logsRef = useRef<HTMLPreElement>(null);

  const isSeries = /serie|tv/i.test(contentType);
  const running = job?.status === "running";

  const load = () => {
    commands
      .getSuggestion(id)
      .then(setSuggestion)
      .catch((err) => toast.error(friendlyError(err)));
    if (tmdbId) {
      commands.getTmdbDetails(tmdbId, contentType).then(setTmdb).catch(() => {});
    }
  };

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
    commands
      .getConfig()
      .then((next) => {
        if (alive) setConfig(next);
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [id, tmdbId, contentType]);

  useEffect(() => {
    const source = customTitle.trim() || tmdb?.title || "";
    if (!source) {
      setSlugPreview("");
      return;
    }
    let alive = true;
    commands
      .slugify(source)
      .then((slug) => {
        if (alive) setSlugPreview(slug);
      })
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [customTitle, tmdb?.title]);

  useEffect(() => {
    let unlistenProgress: (() => void) | undefined;
    let unlistenDone: (() => void) | undefined;
    let disposed = false;
    const apply = (next: PipelineJob) => {
      // Only the job this page is running: stale concurrent jobs must not leak.
      if (next.reportId === id && next.id === activeJobId.current) setJob(next);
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

  const completed = job
    ? job.steps.filter((state) => state.status === "success" || state.status === "skipped").length
    : 0;
  const percent = useMemo(() => Math.round((completed / TOTAL_STEPS) * 100), [completed]);

  const buildEpisodes = (): Array<[number, number]> => {
    const s1 = Math.max(Number(season) || 1, 1);
    const e1 = Math.max(Number(episode) || 1, 1);
    const s2 = Math.max(Number(seasonEnd) || s1, 1);
    const e2 = Math.max(Number(episodeEnd) || e1, 1);
    if (!isSeries) return [[s1, e1]];
    if (s2 !== s1) {
      toast.error("Por ahora el rango debe estar dentro de la misma temporada.");
      return [];
    }
    if (e2 < e1) {
      toast.error("El capítulo final no puede ser menor que el inicial.");
      return [];
    }
    const list: Array<[number, number]> = [];
    for (let ep = e1; ep <= e2 && list.length < 500; ep += 1) list.push([s1, ep]);
    return list;
  };

  const waitForDone = (jobId: string) =>
    new Promise<PipelineJob>((resolve) => {
      let unlisten: (() => void) | undefined;
      void listen<PipelineJob>("pipeline://done", (event) => {
        if (event.payload.id !== jobId) return;
        unlisten?.();
        resolve(event.payload);
      }).then((fn) => {
        unlisten = fn;
      });
    });

  const start = async (fromStep?: string) => {
    const episodes = buildEpisodes();
    if (episodes.length === 0) return;
    chainRef.current.cancelled = false;
    if (activeJobId.current) {
      // Stop any stale job from an earlier run before starting a new one.
      await commands.cancelJob(activeJobId.current).catch(() => {});
    }
    setStarting(true);
    setDownloadItems(
      isSeries && episodes.length > 1
        ? episodes.map(([itemSeason, itemEpisode]) => ({
            season: itemSeason,
            episode: itemEpisode,
            status: "pending" as const,
          }))
        : [],
    );
    const stepMajor = episodes.length > 1;
    const stepGroups: Array<[string, string]> = [
      ["scrape", "download"],
      ["decompress", "decompress"],
      ["register", "register"],
      ["transcode1080", "packageDash"],
      ["verify", "upload"],
      ["update", "update"],
    ];
    const startGroup = fromStep
      ? Math.max(stepGroups.findIndex(([candidate]) => candidate === fromStep), 0)
      : 0;
    const groups: Array<[string | null, string | null]> = stepMajor
      ? stepGroups.slice(startGroup)
      : [[fromStep ?? null, null]];
    const total = episodes.length * groups.length;
    let done = 0;
    try {
      // Step-major like the web/API: every episode goes through one group before the next.
      for (const [first, last] of groups) {
        for (const [index, [epSeason, epEpisode]] of episodes.entries()) {
          if (chainRef.current.cancelled) break;
          done += 1;
          setChainInfo(stepMajor ? { index: done, total } : null);
          if (stepMajor && first === "scrape") {
            setDownloadItems((items) =>
              items.map((item, position) =>
                position === index ? { ...item, status: "running" as const } : item,
              ),
            );
          }
          const jobId = await commands.startPipeline({
            reportId: id,
            tmdbId,
            title: tmdb?.title ?? `TMDB #${tmdbId}`,
            contentType,
            year: tmdb?.year ?? null,
            season: isSeries ? epSeason : null,
            episode: isSeries ? epEpisode : null,
            customTitle: customTitle.trim() || null,
            fromStep: first,
            toStep: last,
            audioTrack: Number(audioTrack) || 0,
            subtitleTrack: Number(subtitleTrack) || 0,
          });
          activeJobId.current = jobId;
          const started = await commands.getJob(jobId);
          if (started) setJob(started);
          const final = stepMajor ? await waitForDone(jobId) : started;
          if (final && stepMajor && first === "scrape") {
            const downloadState = final.steps.find((stepState) => stepState.step === "download");
            const errorState = final.steps.find((stepState) => stepState.status === "error");
            const failed = final.status === "failed" || downloadState?.status === "error";
            setDownloadItems((items) =>
              items.map((item, position) =>
                position === index
                  ? {
                      ...item,
                      status: failed ? ("error" as const) : ("success" as const),
                      message: failed
                        ? downloadState?.message ?? errorState?.message ?? "Error sin detalle"
                        : `episode-${item.episode}.rar`,
                    }
                  : item,
              ),
            );
          }
        }
        if (chainRef.current.cancelled) break;
      }
    } catch (err) {
      toast.error(friendlyError(err));
    } finally {
      setStarting(false);
      setChainInfo(null);
    }
  };

  const reset = () => {
    setJob(null);
    setDownloadItems([]);
    setRarCheck({ checking: false, results: [] });
    setExtraCheck({ kind: null, checking: false, results: [] });
    setChainInfo(null);
  };

  const cancel = async () => {
    chainRef.current.cancelled = true;
    if (!job) return;
    try {
      await commands.cancelJob(job.id);
      toast.info("Cancelación solicitada: el job se detiene al terminar el paso actual.");
    } catch (err) {
      toast.error(friendlyError(err));
    }
  };

  const verifyExtra = async (kind: "mp4" | "transform" | "upload") => {
    const episodes = buildEpisodes();
    if (episodes.length === 0) return;
    setExtraCheck({ kind, checking: true, results: [] });
    try {
      const results: WorkFileStatus[] = [];
      for (const [epSeason, epEpisode] of episodes) {
        if (kind === "upload") {
          const remoteRel = isSeries
            ? `${slugPreview || "slug"}/season-${epSeason}/episode-${epEpisode}/manifest.mpd`
            : `${slugPreview || "slug"}/manifest.mpd`;
          const exists = await commands.checkRemotePath(remoteRel, false);
          results.push({ filename: remoteRel, exists, size: 0 });
          continue;
        }
        const filenames =
          kind === "mp4"
            ? isSeries
              ? [`${slugPreview || "slug"}/season-${epSeason}/episode-${epEpisode}.mp4`]
              : [`${slugPreview || "slug"}.mp4`]
            : [
                `${slugPreview || "slug"}-av1.mkv`,
                `${slugPreview || "slug"}-low.mkv`,
                `${slugPreview || "slug"}/manifest.mpd`,
              ];
        const checked = await commands.checkWorkFiles(
          id,
          isSeries ? epSeason : null,
          isSeries ? epEpisode : null,
          filenames,
        );
        results.push(...checked);
      }
      setExtraCheck({ kind, checking: false, results });
    } catch (err) {
      toast.error(friendlyError(err));
      setExtraCheck({ kind, checking: false, results: [] });
    }
  };

  const verifyRars = async () => {
    const episodes = buildEpisodes();
    if (episodes.length === 0) return;
    setRarCheck({ checking: true, results: [] });
    try {
      const results: WorkFileStatus[] = [];
      for (const [epSeason, epEpisode] of episodes) {
        const filenames = isSeries
          ? [`${slugPreview || "slug"}/season-${epSeason}/episode-${epEpisode}.rar`]
          : [`${slugPreview || "slug"}.rar`];
        const checked = await commands.checkWorkFiles(
          id,
          isSeries ? epSeason : null,
          isSeries ? epEpisode : null,
          filenames,
        );
        results.push(...checked);
      }
      setRarCheck({ checking: false, results });
    } catch (err) {
      setRarCheck({ checking: false, results: [] });
      toast.error(friendlyError(err));
    }
  };

  const status = suggestion
    ? STATUSES.find((option) => option.id === suggestion.statusId) ?? STATUSES[0]
    : null;
  const reportedAt = suggestion
    ? new Date(suggestion.reportedAt).toLocaleString("es-ES", { dateStyle: "medium" })
    : "";
  const rarAllExist = rarCheck.results.length > 0 && rarCheck.results.every((item) => item.exists);
  const expectedRarCount = isSeries
    ? Math.max(1, Math.max(Number(episodeEnd) || 1, 1) - Math.max(Number(episode) || 1, 1) + 1)
    : 1;
  const downloadStepState = job?.steps.find((state) => state.step === "download");

  return (
    <div className="min-h-screen bg-background px-6 py-6 text-white">
      <div className="mx-auto max-w-4xl">
        <button
          onClick={() => withViewTransition(() => navigate(-1))}
          className="inline-flex items-center gap-2 text-sm text-gray-400 hover:text-white"
        >
          <ArrowLeft className="h-4 w-4" /> Volver
        </button>

        {/* Report header */}
        <section className="mt-4 rounded-2xl border border-white/10 bg-[#141414] p-5">
          <div className="flex gap-5">
            <div className="flex h-[140px] w-[96px] shrink-0 items-center justify-center overflow-hidden rounded-lg bg-white/5">
              {tmdb?.posterUrl ? (
                <img src={tmdb.posterUrl} alt={`Póster de ${tmdb.title}`} className="h-full w-full object-cover" />
              ) : isSeries ? (
                <Tv className="h-8 w-8 text-gray-600" />
              ) : (
                <Film className="h-8 w-8 text-gray-600" />
              )}
            </div>

            <div className="min-w-0 flex-1">
              <div className="flex flex-wrap items-center gap-2 text-xs">
                <span className="rounded-full border border-[#e50914]/40 bg-[#e50914]/10 px-2 py-0.5 font-semibold text-red-300">
                  Sugerencia #{id}
                </span>
                <span className="text-gray-400">TMDB #{tmdbId}</span>
                <span className="text-gray-600">·</span>
                <span className="text-gray-400">{contentType || "tipo desconocido"}</span>
              </div>
              <h1 className="mt-2 text-2xl font-bold">{tmdb?.title ?? `Sugerencia #${id}`}</h1>
              <p className="text-sm text-gray-500">Solicitud de contenido TMDB #{tmdbId}</p>

              <label className="mt-4 block text-[11px] font-semibold uppercase tracking-[0.18em] text-gray-400">
                Título personalizado (opcional) — reemplaza al de TMDB para slug y todos los procesos
                <input
                  value={customTitle}
                  onChange={(event) => setCustomTitle(event.target.value)}
                  placeholder={tmdb?.title ?? "Título en TMDB"}
                  className="mt-2 w-full rounded-lg border border-white/10 bg-white/5 px-3 py-2 text-sm normal-case tracking-normal text-white outline-none focus:border-[#e50914]/60"
                />
              </label>
              {slugPreview && (
                <p className="mt-2 text-xs text-gray-500">
                  Se usará para generar: slug en descarga/descompresión/transformación/subida/registro.
                  {" "}Ej:{" "}
                  <span className="text-gray-300">
                    {slugPreview}
                    {isSeries ? "/season-1/episode-1" : ""}
                  </span>
                </p>
              )}

              <div className="mt-3 flex flex-wrap items-center gap-3 text-xs text-gray-500">
                <span className="inline-flex items-center gap-1">
                  <Mail className="h-3.5 w-3.5" /> {suggestion?.userEmail ?? "…"}
                </span>
                <span className="inline-flex items-center gap-1">
                  <CalendarDays className="h-3.5 w-3.5" /> {reportedAt}
                </span>
                {status && (
                  <span className={`rounded-full border px-2 py-0.5 font-medium ${status.className}`}>
                    {suggestion?.statusName ?? status.label}
                  </span>
                )}
              </div>
            </div>

            <div className="hidden w-56 shrink-0 self-start rounded-xl border border-white/10 bg-black/30 p-4 md:block">
              <div className="flex items-center justify-between text-[11px] uppercase tracking-wider text-gray-400">
                <span>Progreso global</span>
                <span className="text-white">{percent}%</span>
              </div>
              <div className="mt-2 h-1.5 rounded-full bg-white/10">
                <div className="h-full rounded-full bg-accent transition-all" style={{ width: `${percent}%` }} />
              </div>
              <p className="mt-2 text-xs text-gray-500">
                {completed} de {TOTAL_STEPS} pasos completados
                {completed === TOTAL_STEPS && <span className="ml-2 text-emerald-400">✨ Listo</span>}
              </p>
            </div>
          </div>
        </section>

        {/* Actions */}
        <div className="mt-4 flex flex-wrap items-center gap-3">
          {running ? (
            <button
              onClick={() => void cancel()}
              className="inline-flex items-center gap-2 rounded-xl border border-white/10 px-4 py-2 text-sm text-gray-300 hover:bg-white/5"
            >
              <Square className="h-3.5 w-3.5" /> Cancelar pipeline
            </button>
          ) : (
            <button
              onClick={() => void start()}
              disabled={starting || !tmdbId}
              className="inline-flex items-center gap-2 rounded-xl bg-gradient-to-b from-[#e50914] to-[#b5060e] px-4 py-2 text-sm font-semibold text-white shadow-lg shadow-[#e50914]/20 disabled:opacity-50"
            >
              {starting ? <Loader2 className="h-4 w-4 animate-spin" /> : <Play className="h-4 w-4" />}
              Ejecutar pipeline completo
            </button>
          )}
          <button
            onClick={() => {
              load();
              toast.info("Datos recargados.");
            }}
            className="inline-flex items-center gap-2 rounded-xl border border-white/10 px-4 py-2 text-sm text-gray-300 hover:bg-white/5"
          >
            <RefreshCw className="h-3.5 w-3.5" /> Reintentar
          </button>
          <button
            onClick={reset}
            disabled={running}
            className="inline-flex items-center gap-2 rounded-xl border border-white/10 px-4 py-2 text-sm text-gray-300 hover:bg-white/5 disabled:opacity-50"
          >
            <RotateCw className="h-3.5 w-3.5" /> Reiniciar
          </button>
          <span className="ml-auto inline-flex items-center gap-2 text-xs text-gray-500">
            <span className="h-1.5 w-1.5 rounded-full bg-emerald-400" />
            API: {config?.apiBaseUrl ?? "no configurada"}
          </span>
        </div>

        {/* Steps */}
        <div className="mt-4 space-y-3">
          {GROUPS.map((group, index) => {
            const state = groupStatus(job, group.steps);
            const badge = BADGES[state];
            const Icon = group.icon;
            const messages = job
              ? group.steps
                  .map((step) => job.steps.find((state) => state.step === step))
                  .filter((stepState) => stepState?.message)
              : [];
            return (
              <section key={group.key} className="rounded-2xl border border-white/10 bg-[#141414] p-5">
                <div className="flex items-start justify-between gap-3">
                  <div className="flex items-start gap-3">
                    <div className={`flex h-10 w-10 shrink-0 items-center justify-center rounded-lg ${group.tone} text-white`}>
                      <Icon className="h-5 w-5" />
                    </div>
                    <div>
                      <p className="text-[11px] uppercase tracking-wider text-gray-500">
                        Paso {index + 1} - {group.key}
                      </p>
                      <h2 className="font-semibold">{group.title}</h2>
                      <p className="text-sm text-gray-500">{group.description}</p>
                    </div>
                  </div>
                  <span className={`inline-flex shrink-0 items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-[10px] font-semibold tracking-wider ${badge.className}`}>
                    {state === "running" ? (
                      <Loader2 className="h-3 w-3 animate-spin" />
                    ) : (
                      <span className="h-1.5 w-1.5 rounded-full bg-current" />
                    )}
                    {badge.label}
                  </span>
                </div>

                {state === "running" && (
                  <div className="mt-3 h-1.5 overflow-hidden rounded-full bg-white/10">
                    <div className="h-full w-[70%] animate-pulse rounded-full bg-gradient-to-r from-sky-500 to-blue-500" />
                  </div>
                )}

                <div className="mt-4 space-y-2 text-xs text-gray-400">
                  <div className="rounded-lg border border-white/10 px-3 py-2">{group.note}</div>
                  {group.key === "transform" && (
                    <div className="grid grid-cols-2 gap-3">
                      <label className="block text-[11px] font-semibold uppercase tracking-[0.15em] text-gray-400">
                        Audio track (solo 1080p)
                        <input
                          type="number"
                          min={0}
                          value={audioTrack}
                          onChange={(event) => setAudioTrack(event.target.value)}
                          className="mt-2 w-full rounded-lg border border-white/10 bg-white/5 px-3 py-1.5 text-sm text-white outline-none focus:border-[#e50914]/60"
                        />
                      </label>
                      <label className="block text-[11px] font-semibold uppercase tracking-[0.15em] text-gray-400">
                        Subtitle track (solo 1080p)
                        <input
                          type="number"
                          min={0}
                          value={subtitleTrack}
                          onChange={(event) => setSubtitleTrack(event.target.value)}
                          className="mt-2 w-full rounded-lg border border-white/10 bg-white/5 px-3 py-1.5 text-sm text-white outline-none focus:border-[#e50914]/60"
                        />
                      </label>
                    </div>
                  )}
                  {messages.map((stepState) => (
                    <div key={stepState!.step} className="rounded-lg border border-white/10 px-3 py-2 text-gray-500">
                      {String(stepState!.step)}: {stepState!.message}
                    </div>
                  ))}
                  {group.key === "download" && isSeries && (
                    <div className="grid grid-cols-4 gap-3 pt-1">
                      {(
                        [
                          ["Temp. inicial", season, setSeason],
                          ["Cap. inicial", episode, setEpisode],
                          ["Temp. final", seasonEnd, setSeasonEnd],
                          ["Cap. final", episodeEnd, setEpisodeEnd],
                        ] as const
                      ).map(([label, value, setValue]) => (
                        <label
                          key={label}
                          className="text-[11px] font-semibold uppercase tracking-[0.18em] text-gray-400"
                        >
                          {label}
                          <input
                            value={value}
                            onChange={(event) => setValue(event.target.value)}
                            inputMode="numeric"
                            className="mt-1.5 w-full rounded-lg border border-white/10 bg-white/5 px-3 py-2 text-sm normal-case tracking-normal text-white outline-none focus:border-[#e50914]/60"
                          />
                        </label>
                      ))}
                    </div>
                  )}
                  {chainInfo && (
                    <p className="text-[11px] text-amber-300">
                      Procesando episodio {chainInfo.index} de {chainInfo.total}…
                    </p>
                  )}
                  {group.key === "download" && downloadItems.length > 0 && (
                    <div className="rounded-lg border border-white/10 bg-white/[0.02] px-3 py-2">
                      <div className="flex items-center justify-between text-[11px] text-gray-400">
                        <span>
                          Progreso episodios ·{" "}
                          {downloadItems.filter((item) => item.status === "success").length}/
                          {downloadItems.length}
                        </span>
                        {downloadItems.some((item) => item.status === "running") && (
                          <span className="text-sky-300">Descargando...</span>
                        )}
                      </div>
                      <ul className="mt-2 space-y-1">
                        {downloadItems.map((item) => (
                          <li
                            key={`${item.season}-${item.episode}`}
                            className={`flex items-center gap-2 rounded px-2 py-1 text-[11px] ${
                              item.status === "running" ? "bg-sky-500/10" : ""
                            }`}
                          >
                            <span className="rounded bg-white/10 px-1.5 py-0.5 font-mono">
                              S{item.season}E{item.episode}
                            </span>
                            <span
                              className={`flex-1 truncate ${
                                item.status === "error" ? "text-red-300" : "text-gray-500"
                              }`}
                            >
                              {item.status === "pending" && "Pendiente"}
                              {item.status === "running" && "Descargando..."}
                              {item.status === "success" && (item.message || "Completado")}
                              {item.status === "error" && (item.message || "Error")}
                            </span>
                            {item.status === "success" ? (
                              <CheckCircle2 className="h-3.5 w-3.5 text-emerald-400" />
                            ) : item.status === "error" ? (
                              <XCircle className="h-3.5 w-3.5 text-red-400" />
                            ) : item.status === "running" ? (
                              <Loader2 className="h-3.5 w-3.5 animate-spin text-sky-400" />
                            ) : (
                              <Clock className="h-3.5 w-3.5 text-gray-600" />
                            )}
                          </li>
                        ))}
                      </ul>
                      <div className="mt-2 h-1.5 overflow-hidden rounded-full bg-white/10">
                        <div
                          className="h-full rounded-full bg-gradient-to-r from-sky-500 to-blue-500 transition-all"
                          style={{
                            width: `${
                              (downloadItems.filter((item) => item.status === "success").length /
                                downloadItems.length) *
                              100
                            }%`,
                          }}
                        />
                      </div>
                    </div>
                  )}
                  {group.key === "download" && (
                    <div className="flex flex-wrap items-center gap-3 rounded-lg border border-white/10 bg-white/[0.02] px-3 py-2 text-[11px] text-gray-400">
                      <FileArchive className="h-4 w-4 shrink-0 text-amber-300" />
                      {rarCheck.checking ? (
                        <span className="text-amber-300">Verificando rars existentes...</span>
                      ) : rarCheck.results.length === 0 ? (
                        <span className="font-mono">
                          Esperado: {expectedRarCount} rar(s) (
                          {isSeries
                            ? `${slugPreview || "slug"}/season-X/episode-Y.rar`
                            : `${slugPreview || "slug"}.rar`}
                          )
                        </span>
                      ) : rarAllExist ? (
                        <span className="text-emerald-300">
                          Rars ya existentes: {rarCheck.results.length} archivo(s) — puedes continuar
                        </span>
                      ) : (
                        <span className="text-amber-300">
                          {rarCheck.results.filter((item) => item.exists).length}/
                          {rarCheck.results.length} rars existentes
                        </span>
                      )}
                      <button
                        onClick={() => void verifyRars()}
                        disabled={rarCheck.checking || running || !tmdbId}
                        className="ml-auto inline-flex items-center gap-1.5 rounded-md border border-white/10 px-2.5 py-1 text-[11px] text-gray-300 hover:bg-white/5 disabled:opacity-50"
                      >
                        <RefreshCw className={`h-3 w-3 ${rarCheck.checking ? "animate-spin" : ""}`} />
                        Verificar rars
                      </button>
                    </div>
                  )}
                  {group.key === "decompress" && (
                    <div className="flex flex-wrap items-center gap-3 rounded-lg border border-white/10 bg-white/[0.02] px-3 py-2 text-[11px] text-gray-400">
                      <FileArchive className="h-4 w-4 shrink-0 text-amber-300" />
                      {extraCheck.kind === "mp4" && extraCheck.checking ? (
                        <span className="text-amber-300">Verificando MP4 existentes...</span>
                      ) : extraCheck.kind === "mp4" && extraCheck.results.length > 0 ? (
                        extraCheck.results.every((item) => item.exists) ? (
                          <span className="text-emerald-300">
                            MP4 ya existentes: {extraCheck.results.length} archivo(s) — puedes continuar
                          </span>
                        ) : (
                          <span className="text-amber-300">
                            {extraCheck.results.filter((item) => item.exists).length}/
                            {extraCheck.results.length} MP4 existentes
                          </span>
                        )
                      ) : (
                        <span className="font-mono">
                          Esperado MP4: {expectedRarCount} archivo(s) (
                          {isSeries
                            ? `${slugPreview || "slug"}/season-X/episode-Y.mp4`
                            : `${slugPreview || "slug"}.mp4`}
                          )
                        </span>
                      )}
                      <button
                        onClick={() => void verifyExtra("mp4")}
                        disabled={extraCheck.checking || running || !tmdbId}
                        className="ml-auto inline-flex items-center gap-1.5 rounded-md border border-white/10 px-2.5 py-1 text-[11px] text-gray-300 hover:bg-white/5 disabled:opacity-50"
                      >
                        <RefreshCw
                          className={`h-3 w-3 ${extraCheck.kind === "mp4" && extraCheck.checking ? "animate-spin" : ""}`}
                        />
                        Verificar MP4
                      </button>
                    </div>
                  )}
                  {group.key === "transform" && (
                    <div className="flex flex-wrap items-center gap-3 rounded-lg border border-white/10 bg-white/[0.02] px-3 py-2 text-[11px] text-gray-400">
                      <FileArchive className="h-4 w-4 shrink-0 text-violet-300" />
                      {extraCheck.kind === "transform" && extraCheck.checking ? (
                        <span className="text-violet-300">Verificando transformados...</span>
                      ) : extraCheck.kind === "transform" && extraCheck.results.length > 0 ? (
                        <span
                          className={
                            extraCheck.results.every((item) => item.exists)
                              ? "text-emerald-300"
                              : "text-violet-300"
                          }
                        >
                          {extraCheck.results.filter((item) => item.exists).length}/
                          {extraCheck.results.length} sub-pasos ya existen (
                          {Math.floor(extraCheck.results.length / 3)} archivo(s) revisados)
                        </span>
                      ) : (
                        <span>Verifica si -av1.mkv, -low.mkv y manifest.mpd ya existen</span>
                      )}
                      <button
                        onClick={() => void verifyExtra("transform")}
                        disabled={extraCheck.checking || running || !tmdbId}
                        className="ml-auto inline-flex items-center gap-1.5 rounded-md border border-white/10 px-2.5 py-1 text-[11px] text-gray-300 hover:bg-white/5 disabled:opacity-50"
                      >
                        <RefreshCw
                          className={`h-3 w-3 ${extraCheck.kind === "transform" && extraCheck.checking ? "animate-spin" : ""}`}
                        />
                        Verificar transformados
                      </button>
                    </div>
                  )}
                  {group.key === "upload" && (
                    <div className="flex flex-wrap items-center gap-3 rounded-lg border border-white/10 bg-white/[0.02] px-3 py-2 text-[11px] text-gray-400">
                      <UploadCloud className="h-4 w-4 shrink-0 text-teal-300" />
                      {extraCheck.kind === "upload" && extraCheck.checking ? (
                        <span className="text-teal-300">Verificando subida remota...</span>
                      ) : extraCheck.kind === "upload" && extraCheck.results.length > 0 ? (
                        <span
                          className={
                            extraCheck.results.every((item) => item.exists)
                              ? "text-emerald-300"
                              : "text-teal-300"
                          }
                        >
                          {extraCheck.results.filter((item) => item.exists).length}/
                          {extraCheck.results.length} manifests en remoto
                          {extraCheck.results.every((item) => item.exists)
                            ? " — Subida verificada"
                            : ""}
                        </span>
                      ) : (
                        <span>Verifica si manifest.mpd ya está en el servidor de streaming</span>
                      )}
                      <button
                        onClick={() => void verifyExtra("upload")}
                        disabled={extraCheck.checking || running || !tmdbId}
                        className="ml-auto inline-flex items-center gap-1.5 rounded-md border border-white/10 px-2.5 py-1 text-[11px] text-gray-300 hover:bg-white/5 disabled:opacity-50"
                      >
                        <RefreshCw
                          className={`h-3 w-3 ${extraCheck.kind === "upload" && extraCheck.checking ? "animate-spin" : ""}`}
                        />
                        Verificar subida
                      </button>
                    </div>
                  )}
                  <div className="flex flex-wrap items-center gap-2 pt-1">
                    <button
                      onClick={() => void start(group.steps[0])}
                      disabled={
                        starting ||
                        running ||
                        !tmdbId ||
                        (index > 0 &&
                          !["success", "skipped"].includes(
                            groupStatus(job, GROUPS[index - 1].steps),
                          ))
                      }
                      title="Completa el paso anterior primero"
                      className="inline-flex items-center gap-2 rounded-lg bg-white px-4 py-1.5 text-sm font-semibold text-black hover:bg-gray-200 disabled:opacity-50"
                    >
                      <Play className="h-3.5 w-3.5" /> Iniciar
                    </button>
                    {group.key === "download" && (
                      <button
                        onClick={() => void start("decompress")}
                        disabled={starting || running}
                        className="inline-flex items-center gap-2 rounded-lg bg-emerald-600 px-4 py-1.5 text-sm font-semibold text-white hover:bg-emerald-500 disabled:opacity-50"
                      >
                        <CheckCircle2 className="h-3.5 w-3.5" /> Ya tengo los archivos — Continuar
                      </button>
                    )}
                    {group.key === "download" && rarAllExist && (
                      <button
                        onClick={() => void start("decompress")}
                        disabled={starting || running}
                        className="inline-flex items-center gap-2 rounded-lg bg-gradient-to-r from-emerald-600 to-emerald-500 px-4 py-1.5 text-sm font-semibold text-white hover:brightness-110 disabled:opacity-50"
                      >
                        <ArrowRight className="h-3.5 w-3.5" /> Continuar a Descomprimir
                      </button>
                    )}
                  </div>
                  {group.key === "download" && downloadStepState?.status === "error" && (
                    <div className="rounded-xl border border-amber-500/20 bg-gradient-to-r from-amber-500/10 to-orange-500/5 p-4">
                      <p className="text-sm font-semibold text-amber-200">
                        No se pudo obtener el contenido automáticamente
                      </p>
                      <p className="mt-1 text-xs text-amber-100/70">
                        El scraper no encontró el archivo. Puedes buscarlo manualmente en estas páginas y
                        colocarlo en la carpeta destino.
                      </p>
                      <div className="mt-3 flex flex-wrap gap-2">
                        <button
                          onClick={() => void openUrl("https://zona-leros.com")}
                          className="rounded-lg border border-white/10 bg-white/5 px-3 py-1.5 text-xs text-white hover:bg-white/10"
                        >
                          zona-leros.com
                        </button>
                        <button
                          onClick={() => void openUrl("https://www.gatonplayseries.com")}
                          className="rounded-lg border border-white/10 bg-white/5 px-3 py-1.5 text-xs text-zinc-300 hover:bg-white/10"
                        >
                          gatonplayseries.com
                        </button>
                      </div>
                      <button
                        onClick={() => void start("decompress")}
                        disabled={starting || running}
                        className="mt-3 w-full rounded-lg bg-gradient-to-r from-emerald-600 to-emerald-500 px-4 py-2 text-sm font-semibold text-white hover:brightness-110 disabled:opacity-50"
                      >
                        Ya está en la carpeta destino — Continuar
                      </button>
                    </div>
                  )}
                </div>
              </section>
            );
          })}
        </div>

        {/* Logs */}
        <section className="mt-4">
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
