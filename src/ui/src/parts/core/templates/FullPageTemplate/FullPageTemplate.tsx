import type { ReactNode } from "react";

interface FullPageTemplateProps {
  children?: ReactNode;
}

const FullPageTemplate = ({ children }: FullPageTemplateProps) => {

  return (
    <div className="relative h-full">
      {children}
    </div>
  );
};

export default FullPageTemplate;
