// « New canvas » (design of CAN-1, CAN-11): a name, and the Projet chosen among
// rows that show its name only, or no Projet; an (i) next to « Project » tells
// the canvas/project rule on hover or focus. A Projet where the caller may not
// create stays, greyed, its tooltip the sentence of the refusal.
import { useState } from "react";
import { Check, Folder, Info } from "lucide-react";
import type { Project } from "./api";
import { Button, Modal, TextInput, Tooltip } from "@pdo/extension-ui";
import { cn } from "./cn";

const PROJECT_RULE =
  "A canvas is in at most one project: its members get its rights, and its nodes start in its primary repository.";

export default function NewCanvasDialog({
  projects,
  initialProject,
  refusal = () => undefined,
  onCreate,
  onClose,
}: {
  projects: Project[];
  initialProject: string | null;
  /** Why the caller may not create a Canvas in a Projet (`null`: none); `undefined` when it may. */
  refusal?: (projectId: string | null) => string | undefined;
  onCreate: (name: string, projectId: string | null) => Promise<void>;
  onClose: () => void;
}) {
  const [name, setName] = useState("");
  const rows: { id: string | null; label: string }[] = [
    ...projects.map((p) => ({ id: p.id, label: p.name })),
    { id: null, label: "No project" },
  ];
  // Opened on a Projet where it is refused: the first one where it is not.
  const [project, setProject] = useState<string | null>(() =>
    refusal(initialProject) ? (rows.find((r) => !refusal(r.id))?.id ?? initialProject) : initialProject,
  );
  const refused = refusal(project);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const submit = async () => {
    if (!name.trim() || busy || refused) return;
    setBusy(true);
    setError(null);
    try {
      await onCreate(name.trim(), project);
    } catch (e) {
      setError(e instanceof Error ? e.message : String(e));
      setBusy(false);
    }
  };
  return (
    <Modal
      title="New canvas"
      onClose={onClose}
      onSubmit={() => void submit()}
      actions={
        <>
          <Button onClick={onClose}>Cancel</Button>
          <Button tone="primary" disabled={!name.trim() || busy} disabledReason={refused} onClick={() => void submit()}>
            Create
          </Button>
        </>
      }
    >
      <form
        className="text-sm"
        onSubmit={(e) => {
          e.preventDefault();
          void submit();
        }}
      >
        <label className="mb-3 block">
          <span className="mb-1 block text-xs text-text-3">Name</span>
          <TextInput
            autoFocus
            data-autofocus=""
            className="w-full"
            value={name}
            placeholder="Agent cockpit"
            onChange={(e) => setName(e.target.value)}
          />
        </label>
        <div className="mb-1 flex items-center gap-1 text-xs text-text-3">
          Project
          <Tooltip label="About projects" description={PROJECT_RULE}>
            <span tabIndex={0} aria-label="About projects" className="inline-flex cursor-help rounded">
              <Info size={12} strokeWidth={1.5} className="text-text-3" />
            </span>
          </Tooltip>
        </div>
        <div className="mb-3 max-h-60 space-y-0.5 overflow-y-auto" role="radiogroup" aria-label="Project">
          {rows.map((r) => {
            const selected = r.id === project;
            const why = refusal(r.id);
            const row = (
              <button
                key={r.id ?? "none"}
                type="button"
                role="radio"
                aria-checked={selected}
                aria-disabled={why ? true : undefined}
                onClick={() => !why && setProject(r.id)}
                className={cn(
                  "flex w-full items-center gap-2 rounded border px-2 py-1.5 text-left",
                  selected ? "border-selected-edge bg-selected text-text" : "border-transparent text-text-2",
                  why ? "cursor-not-allowed opacity-50" : !selected && "hover:bg-hover",
                )}
              >
                <Folder size={13} className={selected ? "shrink-0 text-primary" : "shrink-0 text-text-3"} />
                <span className="truncate">{r.label}</span>
                {selected && <Check size={12} className="ml-auto shrink-0 text-primary" />}
              </button>
            );
            return why ? (
              <Tooltip key={r.id ?? "none"} label={r.label} description={why}>
                {row}
              </Tooltip>
            ) : (
              row
            );
          })}
        </div>
        {error && (
          <div role="alert" className="rounded border border-st-failed/30 bg-st-failed/14 px-2 py-1.5 text-st-failed">
            {error}
          </div>
        )}
      </form>
    </Modal>
  );
}
