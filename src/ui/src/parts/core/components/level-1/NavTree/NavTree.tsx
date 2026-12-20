import { ChevronDownIcon, ChevronRightIcon } from "lucide-react";
import { useState } from "react";
import { cn } from "cn";
import { Button } from "@/parts/core/components/ui/button";

export interface NavTreeGroup {
  id: string;
  label: string;
  items: { id: string; label: string }[];
}

interface NavTreeProps {
  groups: NavTreeGroup[];
  activeId: string | null;
  onSelect: (id: string) => void;
}

const NavTree = ({ groups, activeId, onSelect }: NavTreeProps) => {

  const [closed, setClosed] = useState<string[]>([]);
  const toggle = (id: string) => setClosed((c) => (c.includes(id) ? c.filter((x) => x !== id) : [...c, id]));

  return (
    <div className="flex flex-col gap-0.5 pl-3">
      {groups.map((g) => {
        const open = !closed.includes(g.id);
        return (
          <div key={g.id} className="flex flex-col">
            <Button variant="ghost" className="h-7 w-full justify-start gap-1 px-1.5 text-[11px] text-muted-foreground" aria-expanded={open} onClick={() => toggle(g.id)}>
              {open ? <ChevronDownIcon /> : <ChevronRightIcon />}
              <span className="truncate">{g.label}</span>
            </Button>
            {open &&
              g.items.map((item) => (
                <Button
                  key={item.id}
                  variant="ghost"
                  aria-current={item.id === activeId ? "page" : undefined}
                  className={cn("h-7 w-full justify-start pl-7 text-[11px]", item.id === activeId && "bg-accent font-semibold text-accent-foreground")}
                  onClick={() => onSelect(item.id)}
                >
                  <span className="truncate">{item.label}</span>
                </Button>
              ))}
          </div>
        );
      })}
    </div>
  );
};

export default NavTree;
