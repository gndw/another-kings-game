import type { ReactNode } from "react";

interface CenterTemplateProps {
  children?: ReactNode;
  padding?: number;
}

const CenterTemplate = ({ children, padding = 0 }: CenterTemplateProps) => {

  return (
    <div className="flex h-full items-center justify-center" style={{ padding }}>
      {children}
    </div>
  );
};

export default CenterTemplate;
