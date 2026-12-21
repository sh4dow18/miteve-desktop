import { useState } from "react";
import { Eye, EyeOff, LogIn, Settings } from "lucide-react";

import { commands } from "../../shared/api/client";
import type { SessionInfo } from "../../shared/api/types";
import { friendlyError } from "../../shared/lib/errors";
import { SettingsPanel } from "../settings/SettingsPanel";

interface LoginPageProps {
  onLogin: (session: SessionInfo) => void;
}

export function LoginPage({ onLogin }: LoginPageProps) {
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [showPassword, setShowPassword] = useState(false);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [settingsOpen, setSettingsOpen] = useState(false);

  const submit = async (event: React.FormEvent) => {
    event.preventDefault();
    setSubmitting(true);
    setError(null);
    try {
      const session = await commands.login(email, password);
      onLogin(session);
    } catch (err) {
      setError(friendlyError(err));
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="relative flex min-h-screen items-center justify-center overflow-hidden bg-[#050507] px-4">
      <div className="orb pointer-events-none absolute -top-32 left-1/4 h-96 w-96 rounded-full bg-[#e50914]/20 blur-3xl" />
      <div className="orb orb-slow pointer-events-none absolute -bottom-40 right-1/5 h-[28rem] w-[28rem] rounded-full bg-[#e50914]/10 blur-3xl" />
      <div className="grain pointer-events-none absolute inset-0 opacity-[0.06]" />

      <div className="relative z-10 grid w-full max-w-5xl items-center gap-10 lg:grid-cols-2">
        <section className="hidden lg:block">
          <span className="inline-flex items-center gap-2 rounded-full border border-white/10 bg-white/5 px-4 py-1.5 text-xs uppercase tracking-[0.25em] text-gray-300">
            <LogIn className="h-3.5 w-3.5 text-[#e50914]" />
            Panel de administración
          </span>
          <h1 className="mt-6 text-5xl font-bold leading-tight text-gray-400">
            Gestiona y procesa tu contenido <em className="not-italic text-[#e50914]">desde el escritorio</em>
          </h1>
          <p className="mt-4 max-w-md text-sm text-gray-500">
            Solicitudes de contenido, obtención local y subida final a Miteve. Sin navegador de por medio.
          </p>
          <div className="mt-8 flex gap-3 text-xs text-gray-500">
            <span className="rounded-full border border-white/10 px-3 py-1">Pipeline local</span>
            <span className="rounded-full border border-white/10 px-3 py-1">Sugerencias de la API</span>
            <span className="rounded-full border border-white/10 px-3 py-1">FFmpeg + DASH</span>
          </div>
        </section>

        <section className="rounded-3xl border border-white/10 bg-black/55 p-8 backdrop-blur-xl">
          <h2 className="text-2xl font-semibold text-white">Iniciar sesión</h2>
          <p className="mt-1 text-sm text-gray-400">
            Usa tu cuenta de administrador de Miteve.
          </p>

          <form onSubmit={submit} className="mt-6 space-y-4">
            <label className="block text-[11px] font-semibold uppercase tracking-[0.2em] text-gray-400">
              Email
              <input
                type="email"
                required
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                placeholder="admin@miteve.com"
                className="mt-2 w-full rounded-xl border border-white/10 bg-white/[0.04] px-3 py-2.5 text-sm normal-case tracking-normal text-white outline-none transition focus:border-[#e50914]/60"
              />
            </label>

            <label className="block text-[11px] font-semibold uppercase tracking-[0.2em] text-gray-400">
              Contraseña
              <span className="relative mt-2 block">
                <input
                  type={showPassword ? "text" : "password"}
                  required
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  placeholder="••••••••"
                  className="w-full rounded-xl border border-white/10 bg-white/[0.04] px-3 py-2.5 pr-10 text-sm normal-case tracking-normal text-white outline-none transition focus:border-[#e50914]/60"
                />
                <button
                  type="button"
                  onClick={() => setShowPassword((v) => !v)}
                  aria-label={showPassword ? "Ocultar contraseña" : "Mostrar contraseña"}
                  className="absolute right-2 top-1/2 -translate-y-1/2 rounded-lg p-1.5 text-gray-400 hover:text-white"
                >
                  {showPassword ? <EyeOff className="h-4 w-4" /> : <Eye className="h-4 w-4" />}
                </button>
              </span>
            </label>

            {error && (
              <p role="alert" className="rounded-lg border border-[#e50914]/30 bg-[#e50914]/10 px-3 py-2 text-sm text-red-300">
                {error}
              </p>
            )}

            <button
              type="submit"
              disabled={submitting}
              className="w-full rounded-xl bg-gradient-to-b from-[#e50914] to-[#b5060e] py-2.5 text-sm font-semibold text-white shadow-lg shadow-[#e50914]/25 transition hover:brightness-110 disabled:opacity-60"
            >
              {submitting ? "Iniciando sesión…" : "Iniciar sesión"}
            </button>
          </form>

          <button
            onClick={() => setSettingsOpen(true)}
            className="mt-5 inline-flex items-center gap-2 text-xs text-gray-500 hover:text-gray-300"
          >
            <Settings className="h-3.5 w-3.5" /> Configuración de la conexión
          </button>
        </section>
      </div>

      <SettingsPanel open={settingsOpen} onClose={() => setSettingsOpen(false)} />
    </div>
  );
}
