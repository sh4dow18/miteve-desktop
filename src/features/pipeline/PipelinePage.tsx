import { useNavigate, useParams } from "react-router-dom";
import { ArrowLeft } from "lucide-react";

// Placeholder: replaced by the real pipeline UI in phase 5.
export function PipelinePage() {
  const { reportId } = useParams();
  const navigate = useNavigate();
  return (
    <div className="min-h-screen bg-background px-6 py-6 text-white">
      <button
        onClick={() => navigate(-1)}
        className="inline-flex items-center gap-2 text-sm text-gray-400 hover:text-white"
      >
        <ArrowLeft className="h-4 w-4" /> Volver
      </button>
      <h1 className="mt-6 text-xl font-semibold">Pipeline de la sugerencia #{reportId}</h1>
      <p className="mt-2 text-sm text-gray-500">En construcción…</p>
    </div>
  );
}
