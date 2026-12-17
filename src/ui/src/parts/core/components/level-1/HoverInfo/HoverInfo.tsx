import type { ReactElement } from "react";

import { Tooltip, TooltipContent, TooltipTrigger } from "@/parts/core/components/ui/tooltip";

interface HoverInfoProps {
  text: string | null | undefined;
  children: ReactElement;
}

const HoverInfo = ({ text, children }: HoverInfoProps) => {

  if (!text) {
    return children;
  }

  return (
    <Tooltip>
      <TooltipTrigger asChild>{children}</TooltipTrigger>
      <TooltipContent className="whitespace-pre-line tabular-nums">{text}</TooltipContent>
    </Tooltip>
  );
};

export default HoverInfo;
