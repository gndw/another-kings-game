import type { LucideIcon } from "lucide-react";
import { cn } from "cn";
import { Button } from "@/parts/core/components/ui/button";

interface SideBarItemProps {
  label: string;
  icon: LucideIcon;
  active?: boolean;
  onClick: () => void;
}

const SideBarItem = ({ label, icon: Icon, active = false, onClick }: SideBarItemProps) => {

  return (
    <Button
      variant="ghost"
      aria-current={active ? "page" : undefined}
      onClick={onClick}
      className={cn(
        "h-9 w-full justify-start gap-2.5 px-3 text-xs tracking-wider uppercase",
        active && "bg-accent font-semibold text-accent-foreground",
      )}
    >
      <Icon />
      {label}
    </Button>
  );
};

export default SideBarItem;
