import type { ReactNode } from "react";

interface GameTemplateProps {
  sidebar: ReactNode;
  children?: ReactNode;
}

/** The in-game shell: a fixed left sidebar and the active screen filling the rest. */
const GameTemplate = ({ sidebar, children }: GameTemplateProps) => {

  return (
    <div className="flex h-full">
      <aside className="h-full shrink-0 border-r bg-card">{sidebar}</aside>
      <main className="relative h-full min-w-0 flex-1">{children}</main>
    </div>
  );
};

export default GameTemplate;
