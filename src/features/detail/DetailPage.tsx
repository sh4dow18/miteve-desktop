import { useEffect, useState } from "react";
import { useNavigate, useParams, useSearchParams } from "react-router-dom";
import { ArrowLeft, CalendarDays, ExternalLink, Flame, Star } from "lucide-react";
import { openUrl } from "@tauri-apps/plugin-opener";

import { commands } from "../../shared/api/client";
import type { TmdbDetails } from "../../shared/api/types";
import { friendlyError } from "../../shared/lib/errors";
import { withViewTransition } from "../../shared/lib/viewTransition";

export function DetailPage() {
  const { tmdbId } = useParams();
  const [searchParams] = useSearchParams();
  const navigate = useNavigate();
  const type = searchParams.get("type") ?? "";
  const reportId = searchParams.get("reportId");

  const [details, setDetails] = useState<TmdbDetails | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const id = Number(tmdbId);
    if (!Number.isFinite(id) || id <= 0) {
      setError("Contenido inválido.");
      return;
    }
    let alive = true;
    setDetails(null);
    setError(null);
    commands
      .getTmdbDetails(id, type)
      .then((result) => {
        if (alive) setDetails(result);
      })
      .catch((err) => {
        if (alive) setError(friendlyError(err));
      });
    return () => {
      alive = false;
    };
  }, [tmdbId, type]);

  const isSeries = /serie|tv/i.test(type);
  const filledStars = Math.round((details?.rating ?? 0) / 2);
  const tmdbUrl = `https://www.themoviedb.org/${isSeries ? "tv" : "movie"}/${tmdbId}`;

  return (
    <div className="relative min-h-screen w-full overflow-hidden bg-background text-white">
      <div className="absolute inset-0">
        {details?.backdropUrl ? (
          <img
            src={details.backdropUrl}
            alt=""
            className="h-full w-full object-cover"
          />
        ) : (
          <div className="h-full w-full bg-gradient-to-br from-[#1a0a0c] via-background to-black" />
        )}
        <div className="absolute inset-0 bg-gradient-to-t from-[#0a0a0a] via-[#0a0a0a]/30 to-transparent" />
      </div>

      <button
        onClick={() => withViewTransition(() => navigate(-1))}
        aria-label="Volver"
        className="absolute left-6 top-6 z-20 rounded-full border border-white/15 bg-black/50 p-2 text-gray-200 backdrop-blur transition hover:bg-black/70 hover:text-white"
      >
        <ArrowLeft className="h-5 w-5" />
      </button>

      {error && (
        <div className="absolute right-6 top-6 z-20 max-w-sm rounded-xl border border-[#e50914]/30 bg-[#e50914]/10 px-4 py-3 text-sm text-red-300">
          {error}
        </div>
      )}

      <div className="relative z-10 flex min-h-screen flex-col justify-end px-6 pb-14 pt-40 md:px-10">
        <div className="max-w-4xl" style={{ textShadow: "0 2px 18px rgba(0, 0, 0, 0.85)" }}>
          <h1 className="text-4xl font-bold leading-tight tracking-tight md:text-5xl">
            {details?.title ?? `TMDB #${tmdbId}`}
          </h1>

          <div className="mt-3 flex flex-wrap items-center gap-3 text-sm">
            <span className="flex items-center gap-0.5 text-star" aria-label={`Calificación ${details?.rating ?? 0} de 10`}>
              {Array.from({ length: 5 }, (_, index) => (
                <Star
                  key={index}
                  className={`h-4 w-4 ${index < filledStars ? "fill-current" : "opacity-25"}`}
                />
              ))}
            </span>
            <span className="text-gray-400">({(details?.rating ?? 0).toFixed(1)})</span>
            {details?.year && (
              <span className="inline-flex items-center gap-1 text-gray-400">
                <CalendarDays className="h-3.5 w-3.5" /> {details.year}
              </span>
            )}
            <span className="rounded-full border border-white/20 px-2.5 py-0.5 text-xs text-gray-300">
              {isSeries ? "Serie" : "Película"}
            </span>
            <span className="text-xs text-gray-500">TMDB #{tmdbId}</span>
          </div>

          {details?.tagline && (
            <p className="mt-4 text-sm italic text-gray-300">“{details.tagline}”</p>
          )}

          <p className="mt-4 max-w-3xl whitespace-pre-line text-sm leading-relaxed text-gray-300">
            {details?.overview || "Sin descripción disponible en TMDB."}
          </p>

          {details && details.genres.length > 0 && (
            <div className="mt-5 flex flex-wrap gap-2">
              {details.genres.map((genre) => (
                <span
                  key={genre}
                  className="rounded-full border border-white/15 bg-black/50 px-3 py-1 text-xs text-gray-200 backdrop-blur"
                >
                  {genre}
                </span>
              ))}
            </div>
          )}

          <div className="mt-6 flex flex-wrap gap-3">
            {reportId && (
              <button
                onClick={() => {
                  const params = new URLSearchParams({ tmdbId: String(tmdbId), type });
                  withViewTransition(() => navigate(`/pipeline/${reportId}?${params.toString()}`));
                }}
                className="inline-flex items-center gap-2 rounded-xl bg-gradient-to-b from-[#e50914] to-[#b5060e] px-4 py-2 text-sm font-semibold text-white shadow-lg shadow-[#e50914]/25 transition hover:brightness-110"
              >
                <Flame className="h-4 w-4" /> Obtener contenido
              </button>
            )}
            <button
              onClick={() => void openUrl(tmdbUrl)}
              className="inline-flex items-center gap-2 rounded-xl border border-white/15 bg-black/40 px-4 py-2 text-sm text-gray-200 backdrop-blur transition hover:bg-white/10"
            >
              <ExternalLink className="h-4 w-4" /> Ver en TMDB
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
