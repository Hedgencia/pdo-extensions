// The test double of the core's shared module `@pdo/extension-ui` (Vitest
// substitutes it for the bare specifier, vite.config.ts): what canvas uses of
// it, the clipboard, the probed sockets and the primitives of the shared design
// system. A test reads what was copied in `copied`, the sockets opened in
// `sockets`, and the toasts shown in `toasts`; it writes the journals of the
// Sessions hébergées in `journals`.
import type { ReactNode } from "react";
import { FakeSocket } from "./fakeSocket";

export const version = "0.23.0";
export const major = 0;

/** What `copyToClipboard` received, in order. */
export const copied: string[] = [];

export function copyToClipboard(text: string): Promise<boolean> {
  copied.push(text);
  return Promise.resolve(true);
}

/** The sockets opened, in order. */
export const sockets: FakeSocket[] = [];

export function openProbedSocket(path: string): FakeSocket {
  const socket = new FakeSocket(path);
  sockets.push(socket);
  return socket;
}

// The primitives of the shared design system (API 0.17 to 0.20): their double, the same
// as pm's and iam's.
export * from "./primitives";

/** The journal of each Session hébergée, by its id, oldest first. */
export const journals = new Map<string, { at: string; kind: string }[]>();

/** A Session hébergée, live: here, only its journal. */
export function useHostedSession(session: string) {
  return { session: null, live: [], events: journals.get(session) ?? [], loading: false, error: null };
}

/** The core's session terminal: which session it shows, and the host's zoom. */
export function SessionTerminal({ session, zoom }: { session: string; zoom?: number }) {
  return <div data-testid="session-terminal" data-session={session} data-zoom={zoom ?? 1} />;
}

// The bricks of a Session hébergée's detail (API 0.19): which session each
// shows, and what the host hands them.
export function SessionHeader({ session, name, context, actions }: { session: string; name?: string; context?: ReactNode; actions?: ReactNode }) {
  return (
    <header data-testid="brick-header" data-session={session}>
      <span data-testid="brick-header-name">{name ?? session}</span>
      <span data-testid="brick-header-context">{context}</span>
      {actions}
    </header>
  );
}

export function SessionActions({ session, children }: { session: string; children?: ReactNode }) {
  return (
    <div data-testid="brick-actions" data-session={session}>
      {children}
    </div>
  );
}

export function SessionTabs({ session, details }: { session: string; details?: ReactNode }) {
  return (
    <div data-testid="brick-tabs" data-session={session}>
      {details}
    </div>
  );
}

const brick = (name: string) =>
  function Brick({ session }: { session: string }) {
    return <div data-testid={`brick-${name}`} data-session={session} />;
  };

export const SessionWaiting = brick("waiting");
export const LiveArtifacts = brick("live");
export const TerminalZoom = brick("zoom");
export const SessionInfo = brick("info");
export const SessionConfig = brick("config");
export const SessionEvents = brick("events");
