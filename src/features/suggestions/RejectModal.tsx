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
        aria-describedby="reject-desc"
        className="w-full max-w-md rounded-2xl border border-[#232735] bg-[#13151d] p-6 shadow-2xl"
      >
        <h2 id="reject-title" className="font-display text-lg font-semibold text-[#f3f4f8]">
          Rechazar sugerencia #{report.id}
        </h2>
        <p id="reject-desc" className="mt-1 text-sm text-[#9aa1b4]">
          Explica el motivo (mínimo 5 caracteres). Se enviará al usuario que la solicitó.
        </p>
        <textarea
          rows={4}
          maxLength={500}
          value={reason}
          onChange={(event) => setReason(event.target.value)}
          placeholder="Motivo del rechazo…"
          autoFocus
          className="focus-ring mt-4 w-full resize-none rounded-xl border border-[#232735] bg-[#0e1017] px-3 py-2 text-sm text-[#f3f4f8] placeholder:text-[#6b7286] outline-none"
        />
        <div className="mt-1 text-right text-xs text-[#6b7286]">{reason.length}/500</div>

        <div className="mt-4 flex justify-end gap-3">
          <button
            type="button"
            onClick={onClose}
            className="focus-ring rounded-[10px] px-4 py-2 text-sm text-[#9aa1b4] hover:bg-white/5"
          >
            Cancelar
          </button>
          <button
            type="button"
            onClick={confirm}
            disabled={!valid || saving}
            className="focus-ring rounded-[10px] bg-[#d61a40] px-4 py-2 text-sm font-semibold text-white transition-[filter] hover:brightness-110 disabled:opacity-50"
          >
            {saving ? "Rechazando…" : "Rechazar"}
          </button>
        </div>
      </div>
    </div>
  );
}
