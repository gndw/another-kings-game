import type { FlowKind } from "@/types";

export const FLOW_LABELS: Record<FlowKind, string> = {
  supply: "supplied",
  sale: "sold",
  export: "exported",
  overseas: "bought overseas",
};
