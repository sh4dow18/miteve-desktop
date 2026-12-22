import { useEffect, useState } from "react";

import { commands } from "../../shared/api/client";
import type { AppConfig } from "../../shared/api/types";
import { friendlyError } from "../../shared/lib/errors";

interface SettingsPanelProps {
  open: boolean;
  onClose: () => void;
}

export function SettingsPanel({ open, onClose }: SettingsPanelProps) {
  const [config, setConfig] = useState<AppConfig>({
    apiBaseUrl: null,
    tmdbApiKey: null,
    sshHost: null,
    sshPort: null,
    sshUser: null,
    remoteRoot: null,
    sshPassword: null,
  });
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
        sshHost: config.sshHost?.trim() || null,
        sshPort: config.sshPort ?? null,
        sshUser: config.sshUser?.trim() || null,
        remoteRoot: config.remoteRoot?.trim() || null,
        sshPassword: config.sshPassword || null,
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

        <div className="mt-6 border-t border-white/10 pt-4">
          <h3 className="text-[11px] font-semibold uppercase tracking-[0.2em] text-gray-400">
            Servidor de streaming (SFTP)
          </h3>
          <div className="mt-3 grid grid-cols-[1fr_88px] gap-3">
            <label className="block text-[11px] font-semibold uppercase tracking-[0.2em] text-gray-400">
              Host
              <input
                value={config.sshHost ?? ""}
                onChange={(e) => setConfig({ ...config, sshHost: e.target.value })}
                placeholder="192.168.0.254"
                className="mt-2 w-full rounded-xl border border-white/10 bg-white/5 px-3 py-2 text-sm normal-case tracking-normal text-white outline-none focus:border-[#e50914]/60"
              />
            </label>
            <label className="block text-[11px] font-semibold uppercase tracking-[0.2em] text-gray-400">
              Puerto
              <input
                type="number"
                value={config.sshPort ?? ""}
                onChange={(e) =>
                  setConfig({ ...config, sshPort: e.target.value ? Number(e.target.value) : null })
                }
                placeholder="22"
                className="mt-2 w-full rounded-xl border border-white/10 bg-white/5 px-3 py-2 text-sm normal-case tracking-normal text-white outline-none focus:border-[#e50914]/60"
              />
            </label>
          </div>
          <label className="mt-3 block text-[11px] font-semibold uppercase tracking-[0.2em] text-gray-400">
            Usuario
            <input
              value={config.sshUser ?? ""}
              onChange={(e) => setConfig({ ...config, sshUser: e.target.value })}
              placeholder="sh4dow"
              className="mt-2 w-full rounded-xl border border-white/10 bg-white/5 px-3 py-2 text-sm normal-case tracking-normal text-white outline-none focus:border-[#e50914]/60"
            />
          </label>
          <label className="mt-3 block text-[11px] font-semibold uppercase tracking-[0.2em] text-gray-400">
            Contraseña
            <input
              type="password"
              value={config.sshPassword ?? ""}
              onChange={(e) => setConfig({ ...config, sshPassword: e.target.value })}
              placeholder="guardada en el llavero del sistema"
              className="mt-2 w-full rounded-xl border border-white/10 bg-white/5 px-3 py-2 text-sm normal-case tracking-normal text-white outline-none focus:border-[#e50914]/60"
            />
          </label>
          <label className="mt-3 block text-[11px] font-semibold uppercase tracking-[0.2em] text-gray-400">
            Ruta remota
            <input
              value={config.remoteRoot ?? ""}
              onChange={(e) => setConfig({ ...config, remoteRoot: e.target.value })}
              placeholder="/media/sh4dow-server/Miteve/stream"
              className="mt-2 w-full rounded-xl border border-white/10 bg-white/5 px-3 py-2 text-sm normal-case tracking-normal text-white outline-none focus:border-[#e50914]/60"
            />
          </label>
        </div>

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
