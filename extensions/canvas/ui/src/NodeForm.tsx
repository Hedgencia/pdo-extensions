// The form of a node posed and not started (design of CAN-1, decision 2), in
// its frame: Name, Folder (the Canvas's default, locked with a padlock for who
// may not choose another, the sentence of the refusal in its tooltip), and for an Agent Harness, Model, Effort and an
// optional Initial prompt. The focus lands on the prompt; Enter starts it,
// Shift+Enter goes to the line. A refusal (a full Cap) shows in the frame.
import { useEffect, useMemo, useRef, useState, type KeyboardEvent } from "react";
import { Lock, Play, TriangleAlert } from "lucide-react";
import { Button, Kbd, Segmented, Select, TextArea, TextInput, Tooltip, type SelectOption } from "@pdo/extension-ui";
import type { CanvasNode, HarnessCatalog } from "./api";
import { formValues, HARNESS_FLOOR, type FormValues } from "./nodes";

/** The effort levels shown when the core's settings name none. */
const EFFORTS = ["low", "medium", "high", "xhigh", "max"];

/** The value of « Default » in a select or the efforts. */
const DEFAULT = "";

function Label({ children, hint }: { children: string; hint?: string }) {
  return (
    <span className="mb-1 block text-xs text-text-2">
      {children}
      {hint && <span className="ml-1 text-text-3">{hint}</span>}
    </span>
  );
}

export default function NodeForm({
  node,
  catalog,
  defaultFolder,
  folderRefusal,
  autoFocus,
  error,
  busy,
  onStart,
}: {
  node: CanvasNode;
  catalog: HarnessCatalog | null;
  /** The Canvas's default folder, as shown. */
  defaultFolder: string;
  /** Why the caller may not choose another folder; `undefined` when it may. */
  folderRefusal?: string;
  /** Just posed by this browser: the focus goes in. */
  autoFocus: boolean;
  /** Why the last Start was refused. */
  error: string | null;
  busy: boolean;
  onStart: (values: FormValues) => void;
}) {
  const [values, setValues] = useState<FormValues>(() => formValues(node));
  const set = (change: Partial<FormValues>) => setValues((v) => ({ ...v, ...change }));
  const agent = node.kind === "agent";
  const prompt = useRef<HTMLTextAreaElement>(null);
  const start = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    if (!autoFocus) return;
    // After Excalidraw settled its own focus on the new Element.
    const timer = setTimeout(() => (agent ? prompt.current : start.current)?.focus({ preventScroll: true }), 50);
    return () => clearTimeout(timer);
  }, [autoFocus, agent]);

  const harnesses = catalog?.harnesses.filter((h) => h.installed) ?? [];
  const harnessName =
    values.harness ??
    catalog?.defaultHarness ??
    (harnesses.some((h) => h.name === HARNESS_FLOOR) ? HARNESS_FLOOR : harnesses[0]?.name) ??
    null;
  const harness = catalog?.harnesses.find((h) => h.name === harnessName) ?? null;
  const harnessOptions: SelectOption[] = useMemo(() => {
    const names = harnesses.map((h) => h.name);
    if (harnessName && !names.includes(harnessName)) names.unshift(harnessName);
    return names.map((name) => ({ value: name, label: name }));
  }, [harnesses, harnessName]);
  const defaultModel = harnessName ? catalog?.defaultModels[harnessName] : undefined;
  const modelOptions: SelectOption[] = useMemo(() => {
    const models = [...(harness?.models ?? [])];
    if (values.model && !models.includes(values.model)) models.unshift(values.model);
    return [
      { value: DEFAULT, label: "Default", hint: defaultModel },
      ...models.map((m) => ({ value: m, label: m })),
    ];
  }, [harness, values.model, defaultModel]);
  const efforts = harness ? harness.efforts : EFFORTS;
  const effortItems = [
    { value: DEFAULT, label: "Default" },
    ...efforts.map((e) => ({ value: e, label: e })),
    ...(values.effort && !efforts.includes(values.effort) ? [{ value: values.effort, label: values.effort }] : []),
  ];

  const submit = () => {
    if (busy || !values.name.trim()) return;
    onStart(values);
  };
  // Enter starts the node, wherever the focus is in the form; Shift+Enter is a
  // new line in the prompt.
  const onKeyDown = (e: KeyboardEvent<HTMLElement>) => {
    if (e.key !== "Enter" || e.shiftKey || e.nativeEvent.isComposing) return;
    const target = e.target as HTMLElement;
    if (target.closest("[role='listbox'], [aria-haspopup='listbox']")) return;
    e.preventDefault();
    submit();
  };

  return (
    <form
      className="flex min-h-0 flex-1 flex-col gap-3 overflow-auto p-3 text-sm"
      onSubmit={(e) => {
        e.preventDefault();
        submit();
      }}
      onKeyDown={onKeyDown}
      aria-label={`Start ${node.name}`}
      data-testid="node-form"
    >
      <div className="grid grid-cols-[2fr_3fr] gap-3">
        <label className="pdo-node-live block min-w-0">
          <Label>Name</Label>
          <TextInput className="w-full" value={values.name} onChange={(e) => set({ name: e.target.value })} aria-label="Name" />
        </label>
        <label className="pdo-node-live block min-w-0">
          <Label>Folder</Label>
          {folderRefusal === undefined ? (
            <TextInput
              mono
              className="w-full"
              value={values.folder}
              placeholder={defaultFolder}
              onChange={(e) => set({ folder: e.target.value })}
              aria-label="Folder"
            />
          ) : (
            <Tooltip label={folderRefusal}>
              <span
                className="flex h-6 w-full items-center gap-2 rounded border border-line bg-surface-1 px-2 font-mono text-xs text-text-3"
                aria-label={`Folder: ${defaultFolder}, locked`}
                data-testid="node-folder-locked"
              >
                <span className="truncate">{defaultFolder}</span>
                <Lock size={11} className="ml-auto shrink-0" aria-hidden />
              </span>
            </Tooltip>
          )}
        </label>
      </div>
      {agent && (
        <>
          <div className="grid grid-cols-2 gap-3">
            <div className="pdo-node-live min-w-0">
              <Label>Harness</Label>
              <Select
                label="Harness"
                mono
                className="w-full"
                value={harnessName}
                options={harnessOptions}
                placeholder="Default"
                onChange={(name) => set({ harness: name, model: null, effort: null })}
              />
            </div>
            <div className="pdo-node-live min-w-0">
              <Label hint="optional">Model</Label>
              <Select
                label="Model"
                mono
                className="w-full"
                value={values.model ?? DEFAULT}
                options={modelOptions}
                onChange={(model) => set({ model: model || null })}
              />
            </div>
          </div>
          {(!harness || harness.hasEffort) && (
            <div className="pdo-node-live min-w-0">
              <Label hint="optional">Effort</Label>
              <Segmented
                label="Effort"
                items={effortItems}
                value={values.effort ?? DEFAULT}
                onChange={(effort) => set({ effort: effort || null })}
              />
            </div>
          )}
          <label className="pdo-node-live flex min-h-0 flex-1 flex-col">
            <Label hint="optional">Initial prompt</Label>
            <TextArea
              ref={prompt}
              mono
              className="min-h-16 w-full flex-1 resize-none"
              value={values.prompt}
              placeholder="What should this agent do? Leave empty to start on an empty prompt."
              onChange={(e) => set({ prompt: e.target.value })}
              aria-label="Initial prompt"
            />
          </label>
        </>
      )}
      {!agent && <div className="flex-1" />}
      {error && (
        <div
          role="alert"
          className="flex items-start gap-2 rounded border border-st-failed/30 bg-st-failed/14 px-2 py-1.5 text-st-failed"
          data-testid="node-error"
        >
          <TriangleAlert size={13} className="mt-0.5 shrink-0" aria-hidden />
          <span>{error}</span>
        </div>
      )}
      <div className="flex items-center gap-1.5 text-xs text-text-3">
        <Kbd>Enter</Kbd> to start
        {agent && (
          <>
            <span aria-hidden>·</span>
            <Kbd>Shift+Enter</Kbd> new line
          </>
        )}
        <Button
          ref={start}
          type="submit"
          tone="primary"
          icon={Play}
          className="pdo-node-live ml-auto"
          disabled={busy || !values.name.trim()}
          data-testid="node-start"
        >
          Start
        </Button>
      </div>
    </form>
  );
}
