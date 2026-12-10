import type { ReactNode } from "react";

interface PageTemplateProps {
  top?: ReactNode;
  children?: ReactNode;
}

/** A plain, scrollable page for list and table screens: a header above the content. */
const PageTemplate = ({ top, children }: PageTemplateProps) => {

  return (
    <div className="flex h-full flex-col">
      {top && <div className="shrink-0 border-b px-6 py-4">{top}</div>}
      <div className="min-h-0 flex-1 overflow-auto px-6 py-4">{children}</div>
    </div>
  );
};

export default PageTemplate;
