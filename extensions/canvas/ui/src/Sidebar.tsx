// The sidebar of the canvas page (design of CAN-1, decision 11), on pm's
// model: one collapsible SectionLabel per Projet, then « No project », a « + »
// on hovering a group, `h-7` rows with a ⋯ menu (Rename, Project, Copy link,
// Move to trash). At the bottom, « + » (New canvas) and the Trash as an icon
// with its count. At the right of a Canvas's name, its active nodes: a dot and
// their number, amber when one waits for someone (CAN-5). A gesture the caller
// may not make stays, greyed, with the sentence of its refusal.
import { useState } from "react";
import { ChevronDown, ChevronRight, Link2, MoreHorizontal, NotebookPen, Pencil, Plus, Trash2 } from "lucide-react";
import { Menu, Tooltip, type MenuEntry } from "@pdo/extension-ui";
import { refusalOf, type Canvas, type Project } from "./api";
import { NO_PROJECT, type Group } from "./model";
import InlineEdit from "./InlineEdit";
import { SectionLabel } from "./elements";
import { cn } from "./cn";

const row = "group/row flex h-7 w-full cursor-pointer items-center gap-1.5 rounded px-2 text-left transition-colors";

export interface SidebarProps {
  groups: Group[];
  projects: Project[];
  /** The Canvas open, if any. */
  activeId: string | null;
  trashOpen: boolean;
  trashCount: number;
  onOpen: (id: string) => void;
  onOpenTrash: () => void;
  /** « + »: a new Canvas, in a Projet (`null`: none) when asked from a group. */
  onNew: (projectId: string | null | undefined) => void;
  /** Why the caller may not create a Canvas in a Projet (`null`: none); `undefined` when it may. */
  createRefusal: (projectId: string | null) => string | undefined;
  /** Why the caller may create a Canvas nowhere: the bottom « + » greyed. */
  newRefusal?: string;
  onRename: (canvas: Canvas, name: string) => void;
  onAttach: (canvas: Canvas, projectId: string | null) => void;
  onCopyLink: (canvas: Canvas) => void;
  onTrash: (canvas: Canvas) => void;
}

export default function Sidebar(props: SidebarProps) {
  const { groups, trashOpen, trashCount, onOpenTrash, onNew, newRefusal } = props;
  return (
    <nav
      className="relative flex w-[248px] shrink-0 flex-col border-r border-line bg-surface-1 text-sm"
      aria-label="Canvases"
      data-testid="canvas-sidebar"
    >
      <div className="flex-1 overflow-y-auto p-2">
        {groups.map((group) => (
          <GroupSection key={group.key} group={group} {...props} />
        ))}
      </div>
      <div className="flex items-center gap-1 border-t border-line p-2">
        <Tooltip label="New canvas" description={newRefusal} side="top">
          <button
            type="button"
            onClick={() => !newRefusal && onNew(undefined)}
            aria-label="New canvas"
            aria-disabled={newRefusal ? true : undefined}
            className={cn(
              "grid h-7 w-7 place-items-center rounded text-text-3",
              newRefusal ? "cursor-not-allowed opacity-50" : "hover:bg-hover hover:text-text",
            )}
            data-testid="canvas-sidebar-new"
          >
            <Plus size={14} />
          </button>
        </Tooltip>
        <span className="ml-auto" />
        <Tooltip label="Trash" description={`${trashCount} canvas${trashCount === 1 ? "" : "es"}`} side="top">
          <button
            type="button"
            onClick={onOpenTrash}
            aria-current={trashOpen ? "page" : undefined}
            aria-label="Trash"
            className={cn(
              "relative grid h-7 w-7 place-items-center rounded",
              trashOpen ? "bg-active text-text" : "text-text-3 hover:bg-hover hover:text-text",
            )}
            data-testid="canvas-sidebar-trash"
          >
            <Trash2 size={14} />
            {trashCount > 0 && (
              <span
                className="absolute -top-0.5 -right-0.5 grid h-3.5 min-w-3.5 place-items-center rounded-full bg-active px-0.5 font-mono text-2xs text-text-2"
                data-testid="canvas-sidebar-trash-count"
              >
                {trashCount}
              </span>
            )}
          </button>
        </Tooltip>
      </div>
    </nav>
  );
}

function GroupSection({ group, onNew, ...props }: SidebarProps & { group: Group }) {
  const [open, setOpen] = useState(true);
  const refusal = props.createRefusal(group.projectId);
  return (
    <section
      className="group/sec mb-3"
      aria-label={group.label}
      data-testid={`canvas-group-${group.projectId ?? NO_PROJECT}`}
    >
      <SectionLabel
        action={
          <Tooltip label={`New canvas in ${group.label}`} description={refusal}>
            <button
              type="button"
              onClick={() => !refusal && onNew(group.projectId)}
              aria-label={`New canvas in ${group.label}`}
              aria-disabled={refusal ? true : undefined}
              className={cn(
                "hidden h-5 w-5 place-items-center rounded text-text-3 group-hover/sec:grid",
                refusal ? "cursor-not-allowed opacity-50" : "hover:bg-hover hover:text-text",
              )}
            >
              <Plus size={12} />
            </button>
          </Tooltip>
        }
      >
        <button
          type="button"
          onClick={() => setOpen(!open)}
          aria-expanded={open}
          className="flex items-center gap-1 uppercase"
        >
          {open ? <ChevronDown size={11} /> : <ChevronRight size={11} />} {group.label}
        </button>
      </SectionLabel>
      {open && (
        <div className="space-y-0.5">
          {group.canvases.length === 0 && (
            <div className="px-2 py-1 text-xs text-text-3">
              No canvas yet.
            </div>
          )}
          {group.canvases.map((canvas) => (
            <CanvasRow key={canvas.id} canvas={canvas} onNew={onNew} {...props} />
          ))}
        </div>
      )}
    </section>
  );
}

function CanvasRow({
  canvas,
  projects,
  activeId,
  onOpen,
  onRename,
  onAttach,
  onCopyLink,
  onTrash,
}: SidebarProps & { canvas: Canvas }) {
  const [renaming, setRenaming] = useState(false);
  const active = activeId === canvas.id;
  if (renaming) {
    return (
      <div className="px-1 py-0.5">
        <InlineEdit
          value={canvas.name}
          label="Canvas name"
          onCommit={(name) => onRename(canvas, name)}
          onDone={() => setRenaming(false)}
        />
      </div>
    );
  }
  // The Projets offered: the core's, and the Canvas's own when the core does
  // not list it (a Projet the caller cannot read).
  const choices =
    canvas.project_id && !projects.some((p) => p.id === canvas.project_id)
      ? [...projects, { id: canvas.project_id, name: canvas.project_name ?? canvas.project_id, members: [] }]
      : projects;
  const attach = (projectId: string | null) => {
    if (projectId !== canvas.project_id) onAttach(canvas, projectId);
  };
  // Refused, an entry stays greyed: the menu says why at its foot.
  const write = refusalOf(canvas, "write");
  const trash = refusalOf(canvas, "trash");
  const entries: MenuEntry[] = [
    { label: "Rename", icon: Pencil, disabledReason: write, onSelect: () => setRenaming(true) },
    { kind: "label", label: "Project" },
    ...choices.map((p) => ({
      label: p.name,
      radio: true,
      checked: p.id === canvas.project_id,
      disabledReason: write,
      onSelect: () => attach(p.id),
    })),
    { label: "No project", radio: true, checked: canvas.project_id === null, disabledReason: write, onSelect: () => attach(null) },
    { kind: "separator" },
    { label: "Copy link", icon: Link2, onSelect: () => onCopyLink(canvas) },
    { kind: "separator" },
    { label: "Move to trash", icon: Trash2, danger: true, disabledReason: trash, onSelect: () => onTrash(canvas) },
  ];
  return (
    <div
      role="button"
      tabIndex={0}
      aria-current={active ? "page" : undefined}
      aria-label={canvas.name}
      className={cn(row, active ? "bg-active text-text" : "text-text-2 hover:bg-hover")}
      // A click in the ⋯ menu (rendered in a layer) bubbles here through the
      // React tree: only a gesture on the row itself opens the Canvas.
      onClick={(e) => {
        if (e.currentTarget.contains(e.target as Node)) onOpen(canvas.id);
      }}
      onKeyDown={(e) => {
        if (e.key === "Enter" && e.target === e.currentTarget) onOpen(canvas.id);
      }}
      data-testid={`canvas-row-${canvas.id}`}
    >
      <NotebookPen size={13} className="shrink-0 text-text-3" />
      <span className="truncate">{canvas.name}</span>
      <ActiveNodes counts={canvas.nodes} />
      <span className="ml-auto flex shrink-0" onClick={(e) => e.stopPropagation()}>
        <Menu
          label={`Actions for ${canvas.name}`}
          trigger={({ open, toggle }) => (
            <button
              type="button"
              onClick={toggle}
              aria-label={`Actions for ${canvas.name}`}
              aria-haspopup="menu"
              aria-expanded={open}
              className={cn(
                "h-5 w-5 shrink-0 cursor-pointer place-items-center rounded text-text-3 hover:bg-hover hover:text-text",
                open ? "grid" : "hidden group-hover/row:grid",
              )}
            >
              <MoreHorizontal size={12} />
            </button>
          )}
          entries={entries}
        />
      </span>
    </div>
  );
}

/**
 * The nodes of a Canvas that hold a session (design of CAN-1, decision 11): a
 * dot and their number, amber when one of them waits for someone.
 */
function ActiveNodes({ counts }: { counts: Canvas["nodes"] | undefined }) {
  if (!counts || counts.active === 0) return null;
  const waiting = counts.awaiting > 0;
  const label = `${counts.active} active node${counts.active > 1 ? "s" : ""}${
    waiting ? `, ${counts.awaiting} awaiting you` : ""
  }`;
  return (
    <span
      className={cn("flex shrink-0 items-center gap-1 text-2xs", waiting ? "text-st-await" : "text-st-running")}
      title={label}
      aria-label={label}
      data-testid="canvas-active-nodes"
      data-awaiting={waiting || undefined}
    >
      <span className="h-1.5 w-1.5 rounded-full bg-current" aria-hidden />
      {counts.active}
    </span>
  );
}
