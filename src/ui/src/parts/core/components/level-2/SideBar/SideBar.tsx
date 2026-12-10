import type { LucideIcon } from "lucide-react";
import SideBarItem from "../../level-1/SideBarItem/SideBarItem";

export interface SideBarOption<T extends string> {
  id: T;
  label: string;
  icon: LucideIcon;
}

interface SideBarProps<T extends string> {
  options: SideBarOption<T>[];
  activeId: T;
  onSelect: (id: T) => void;
}

const SideBar = <T extends string,>({ options, activeId, onSelect }: SideBarProps<T>) => {

  return (
    <nav className="flex h-full w-44 flex-col gap-1 p-2">
      {options.map((option) => (
        <SideBarItem
          key={option.id}
          label={option.label}
          icon={option.icon}
          active={option.id === activeId}
          onClick={() => onSelect(option.id)}
        />
      ))}
    </nav>
  );
};

export default SideBar;
