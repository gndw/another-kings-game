import type { ReactElement } from "react";

import { Tooltip, TooltipContent, TooltipTrigger } from "@/parts/core/components/ui/tooltip";

interface HoverInfoProps {
  /** What to say, one line for each "\n"; nothing to say leaves the child as it is. */
  text: string | null | undefined;
  /** One element, which the mouse rests on. */
  children: ReactElement;
}

/**
 * A note shown while the mouse rests on its child, in place of a `title`: it stays open as the days go by, its
 * text following the data, where a `title` closes each time its text changes.
 */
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
