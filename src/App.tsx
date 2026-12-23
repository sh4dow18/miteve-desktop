import { useEffect, useState } from "react";
import { HashRouter, Navigate, Route, Routes, useNavigate } from "react-router-dom";
import { Toaster } from "sonner";

import { commands } from "./shared/api/client";
import type { SessionInfo } from "./shared/api/types";
import { withViewTransition } from "./shared/lib/viewTransition";
import { DetailPage } from "./features/detail/DetailPage";
import { LoginPage } from "./features/login/LoginPage";
import { PipelinePage } from "./features/pipeline/PipelinePage";
import { SuggestionsPage } from "./features/suggestions/SuggestionsPage";

function AppRoutes({
  session,
  onSession,
}: {
  session: SessionInfo | null;
  onSession: (session: SessionInfo | null) => void;
}) {
  const navigate = useNavigate();

  const logout = async () => {
    await commands.logout();
    onSession(null);
    withViewTransition(() => navigate("/", { replace: true }));
  };

  const canAdmin = session?.authorities.includes("read-admin-page") ?? false;

  return (
    <Routes>
      <Route
        path="/"
        element={
          session ? (
            <Navigate to="/suggestions" replace />
          ) : (
            <LoginPage
              onLogin={(next) => {
                onSession(next);
                withViewTransition(() => navigate("/suggestions", { replace: true }));
              }}
            />
          )
        }
      />
      <Route
        path="/suggestions"
        element={
          !session ? (
            <Navigate to="/" replace />
          ) : canAdmin ? (
            <SuggestionsPage session={session} onLogout={logout} />
          ) : (
            <Forbidden onLogout={logout} />
          )
        }
      />
      <Route
        path="/pipeline/:reportId"
        element={!session ? <Navigate to="/" replace /> : <PipelinePage />}
      />
      <Route
        path="/detail/:tmdbId"
        element={!session ? <Navigate to="/" replace /> : <DetailPage />}
      />
      <Route path="*" element={<Navigate to="/" replace />} />
    </Routes>
  );
}

function Forbidden({ onLogout }: { onLogout: () => void }) {
  return (
    <div className="flex min-h-screen flex-col items-center justify-center gap-4 bg-[#050507] text-center text-gray-300">
      <h1 className="text-4xl font-bold text-white">404</h1>
      <p className="text-sm">
        Tu cuenta no tiene el permiso <code className="text-[#e50914]">read-admin-page</code>.
      </p>
      <button onClick={onLogout} className="rounded-xl border border-white/10 px-4 py-2 text-sm hover:bg-white/5">
        Cerrar sesión
      </button>
    </div>
  );
}

function Splash() {
  return (
    <div className="flex min-h-screen items-center justify-center bg-[#050507] text-sm text-gray-500">
      Cargando…
    </div>
  );
}

export default function App() {
  const [session, setSession] = useState<SessionInfo | null | undefined>(undefined);

  useEffect(() => {
    commands
      .getSession()
      .then((restored) => setSession(restored))
      .catch(() => setSession(null));
  }, []);

  if (session === undefined) return <Splash />;

  return (
    <HashRouter>
      <Toaster theme="dark" position="bottom-right" richColors />
      <AppRoutes session={session} onSession={setSession} />
    </HashRouter>
  );
}
