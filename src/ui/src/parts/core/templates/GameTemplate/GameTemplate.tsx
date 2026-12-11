import type { ReactNode } from "react";

interface GameTemplateProps {
  sidebar: ReactNode;
  /** The bar across the full width of the window, above the sidebar and the screen. */
  top?: ReactNode;
  children?: ReactNode;
}

/** The in-game shell: a top bar across the whole width, then a fixed left sidebar and the active screen filling the rest. */
const GameTemplate = ({ sidebar, top, children }: GameTemplateProps) => {

  return (
    <div className="flex h-full flex-col">
      {top && <header className="flex h-11 shrink-0 items-center border-b bg-card px-4">{top}</header>}
      <div className="flex min-h-0 flex-1">
        <aside className="h-full shrink-0 border-r bg-card">{sidebar}</aside>
        <main className="relative h-full min-w-0 flex-1">{children}</main>
      </div>
    </div>
  );
};

export default GameTemplate;
