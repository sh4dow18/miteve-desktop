import { useEffect, useState } from "react";

import { commands } from "../../shared/api/client";
import type { AppConfig } from "../../shared/api/types";
import { friendlyError } from "../../shared/lib/errors";

interface SettingsPanelProps {
  open: boolean;
  onClose: () => void;
}

export function SettingsPanel({ open, onClose }: SettingsPanelProps) {
  const [config, setConfig] = useState<AppConfig>({ apiBaseUrl: null, tmdbApiKey: null });
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!open) return;
    setError(null);
    commands
      .getConfig()
      .then(setConfig)
      .catch((err) => setError(friendlyError(err)));
  }, [open]);

  if (!open) return null;

  const save = async () => {
    setSaving(true);
    setError(null);
    try {
      await commands.setConfig({
        apiBaseUrl: config.apiBaseUrl?.trim() || null,
        tmdbApiKey: config.tmdbApiKey?.trim() || null,
      });
      onClose();
    } catch (err) {
      setError(friendlyError(err));
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
      <div className="w-full max-w-md rounded-2xl border border-white/10 bg-[#0b0b0f] p-6 shadow-2xl">
        <h2 className="text-lg font-semibold text-white">Ajustes</h2>
        <p className="mt-1 text-sm text-gray-400">
          Configuración guardada localmente en tu equipo.
        </p>

        <label className="mt-5 block text-[11px] font-semibold uppercase tracking-[0.2em] text-gray-400">
          URL de la API
          <input
            value={config.apiBaseUrl ?? ""}
            onChange={(e) => setConfig({ ...config, apiBaseUrl: e.target.value })}
            placeholder="https://servidor/new-api"
            className="mt-2 w-full rounded-xl border border-white/10 bg-white/5 px-3 py-2 text-sm normal-case tracking-normal text-white outline-none focus:border-[#e50914]/60"
          />
        </label>

        <label className="mt-4 block text-[11px] font-semibold uppercase tracking-[0.2em] text-gray-400">
          TMDB API key
          <input
            value={config.tmdbApiKey ?? ""}
            onChange={(e) => setConfig({ ...config, tmdbApiKey: e.target.value })}
            placeholder="opcional por ahora"
            className="mt-2 w-full rounded-xl border border-white/10 bg-white/5 px-3 py-2 text-sm normal-case tracking-normal text-white outline-none focus:border-[#e50914]/60"
          />
        </label>

        {error && (
          <p className="mt-4 rounded-lg border border-[#e50914]/30 bg-[#e50914]/10 px-3 py-2 text-sm text-red-300">
            {error}
          </p>
        )}

        <div className="mt-6 flex justify-end gap-3">
          <button
            onClick={onClose}
            className="rounded-xl px-4 py-2 text-sm text-gray-300 hover:bg-white/5"
          >
            Cancelar
          </button>
          <button
            onClick={save}
            disabled={saving}
            className="rounded-xl bg-gradient-to-b from-[#e50914] to-[#b5060e] px-4 py-2 text-sm font-semibold text-white shadow-lg shadow-[#e50914]/20 disabled:opacity-60"
          >
            {saving ? "Guardando…" : "Guardar"}
          </button>
        </div>
      </div>
    </div>
  );
}
