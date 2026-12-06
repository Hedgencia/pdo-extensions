// The Trash of canvas (design of CAN-1): one card per Canvas, its Projet and
// when it was deleted, Restore, and Delete forever: greyed, with the sentence
// of the refusal, for who has not the right.
import { useState } from "react";
import { NotebookPen, RotateCcw, Trash2 } from "lucide-react";
import { refusalOf, type Canvas } from "./api";
import { timeAgo } from "./model";
import { Button, ConfirmDialog } from "@pdo/extension-ui";

export default function Trash({
  canvases,
  onRestore,
  onPurge,
}: {
  canvases: Canvas[] | null;
  onRestore: (canvas: Canvas) => void;
  onPurge: (canvas: Canvas) => void;
}) {
  const [confirming, setConfirming] = useState<Canvas | null>(null);
  return (
    <div className="min-h-0 flex-1 overflow-y-auto px-6 py-5 text-sm" data-testid="canvas-trash">
      <div className="mb-1 flex items-center gap-2">
        <Trash2 size={16} className="text-text-3" />
        <h1 className="text-xl font-semibold text-text">Trash</h1>
      </div>
      <p className="mb-4 text-text-3">Restoring a canvas brings back its elements and its nodes, ended.</p>
      {canvases !== null && canvases.length === 0 ? (
        <div className="py-12 text-center text-text-3">The trash is empty.</div>
      ) : (
        <div className="max-w-[720px] space-y-2">
          {(canvases ?? []).map((c) => (
            <div
              key={c.id}
              className="flex items-center gap-3 rounded-md border border-line bg-surface-1 px-3 py-2"
              data-testid={`canvas-trash-${c.id}`}
            >
              <NotebookPen size={13} className="shrink-0 text-text-3" />
              <span className="truncate font-medium text-text">{c.name}</span>
              <span className="truncate font-mono text-xs text-text-3">
                {[c.project_name ?? (c.project_id ? c.project_id : "no project"), c.trashed_at ? `deleted ${timeAgo(c.trashed_at)}` : null]
                  .filter(Boolean)
                  .join(" · ")}
              </span>
              <span className="ml-auto flex shrink-0 gap-2">
                <Button icon={RotateCcw} disabledReason={refusalOf(c, "restore")} onClick={() => onRestore(c)}>
                  Restore
                </Button>
                <Button tone="danger" disabledReason={refusalOf(c, "purge")} onClick={() => setConfirming(c)}>
                  Delete forever
                </Button>
              </span>
            </div>
          ))}
        </div>
      )}
      {confirming && (
        <ConfirmDialog
          title="Delete this canvas?"
          target={confirming.name}
          consequence="This cannot be undone."
          actionLabel="Delete"
          danger
          onClose={() => setConfirming(null)}
          onConfirm={() => {
            onPurge(confirming);
            setConfirming(null);
          }}
        >
          <p className="text-text-3">Its elements and images are deleted for good.</p>
        </ConfirmDialog>
      )}
    </div>
  );
}
