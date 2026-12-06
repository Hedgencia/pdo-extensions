// What canvas draws that the shared design system's primitives do not
// (`@pdo/extension-ui`): the caps header of a group of the sidebar, with its
// action on hover. Only the core's roles and type scale: a theme or the UI
// scale follows.
import type { ReactNode } from "react";

export function SectionLabel({ children, action }: { children: ReactNode; action?: ReactNode }) {
  return (
    <div className="group/sec flex h-6 items-center justify-between px-2 text-2xs font-medium tracking-wide text-text-3 uppercase">
      <span>{children}</span>
      {action}
    </div>
  );
}
