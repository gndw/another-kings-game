import { TriangleAlertIcon } from "lucide-react";
import { Button } from "@/parts/core/components/ui/button";

interface ResourceTab {
  id: string;
  name: string;
  short: boolean;
}

interface ResourceTabsProps {
  resources: ResourceTab[];
  selectedId: string;
  onSelect: (resourceId: string) => void;
}

const ResourceTabs = ({ resources, selectedId, onSelect }: ResourceTabsProps) => {

  return (
    <div role="group" aria-label="Resource" className="flex flex-wrap gap-1">
      {resources.map((r) => (
        <Button
          key={r.id}
          variant={r.id === selectedId ? "secondary" : "ghost"}
          size="xs"
          className={`text-xs ${r.id === selectedId ? "font-semibold" : "font-normal"}`}
          aria-pressed={r.id === selectedId}
          onClick={() => onSelect(r.id)}
        >
          {r.short && <TriangleAlertIcon className="size-3 fill-warning text-warning-text" aria-label="short" />}
          {r.name}
        </Button>
      ))}
    </div>
  );
};

export default ResourceTabs;
