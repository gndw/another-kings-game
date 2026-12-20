import type { LucideIcon } from "lucide-react";
import type { ReactNode } from "react";
import SideBarItem from "../../level-1/SideBarItem/SideBarItem";

export interface SideBarOption<T extends string> {
  id: T;
  label: string;
  icon: LucideIcon;
}

interface SideBarProps<T extends string> {
  options: SideBarOption<T>[];
  activeId: T;
  below?: Partial<Record<T, ReactNode>>;
  onSelect: (id: T) => void;
}

const SideBar = <T extends string,>({ options, activeId, below, onSelect }: SideBarProps<T>) => {

  return (
    <nav className="flex h-full w-52 flex-col gap-1 overflow-y-auto p-2">
      {options.map((option) => (
        <div key={option.id} className="flex flex-col gap-0.5">
          <SideBarItem label={option.label} icon={option.icon} active={option.id === activeId} onClick={() => onSelect(option.id)} />
          {option.id === activeId && below?.[option.id]}
        </div>
      ))}
    </nav>
  );
};

export default SideBar;
