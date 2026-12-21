import { useEffect, useState } from "react";

import type { SuggestedContentReport } from "../../shared/api/types";

interface RejectModalProps {
  report: SuggestedContentReport | null;
  onClose: () => void;
  onConfirm: (reason: string) => Promise<void>;
}

export function RejectModal({ report, onClose, onConfirm }: RejectModalProps) {
  const [reason, setReason] = useState("");
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    setReason("");
    setSaving(false);
  }, [report]);

  if (!report) return null;

  const valid = reason.trim().length >= 5;

  const confirm = async () => {
    if (!valid) return;
    setSaving(true);
    try {
      await onConfirm(reason.trim());
    } finally {
      setSaving(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-sm">
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby="reject-title"
        className="w-full max-w-md rounded-2xl border border-white/10 bg-[#0b0b0f] p-6 shadow-2xl"
      >
        <h2 id="reject-title" className="text-lg font-semibold text-white">
          Rechazar sugerencia #{report.id}
        </h2>
        <p className="mt-1 text-sm text-gray-400">
          Explica el motivo (mínimo 5 caracteres). Se enviará al usuario que la solicitó.
        </p>
        <textarea
          rows={4}
          maxLength={500}
          value={reason}
          onChange={(event) => setReason(event.target.value)}
          placeholder="Motivo del rechazo…"
          autoFocus
          className="mt-4 w-full resize-none rounded-xl border border-white/10 bg-white/5 px-3 py-2 text-sm text-white outline-none focus:border-[#e50914]/60"
        />
        <div className="mt-1 text-right text-xs text-gray-600">{reason.length}/500</div>

        <div className="mt-4 flex justify-end gap-3">
          <button onClick={onClose} className="rounded-xl px-4 py-2 text-sm text-gray-300 hover:bg-white/5">
            Cancelar
          </button>
          <button
            onClick={confirm}
            disabled={!valid || saving}
            className="rounded-xl bg-gradient-to-b from-[#e50914] to-[#b5060e] px-4 py-2 text-sm font-semibold text-white shadow-lg shadow-[#e50914]/20 disabled:opacity-50"
          >
            {saving ? "Rechazando…" : "Rechazar"}
          </button>
        </div>
      </div>
    </div>
  );
}
