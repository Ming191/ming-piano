import React, { useId, useRef } from 'react';
import { Check, ChevronDown } from 'lucide-react';

export interface SelectOptionItem {
  value: string;
  label: string;
}

interface M3SelectMenuProps {
  value: string;
  options: SelectOptionItem[];
  onChange: (value: string) => void;
  minWidth?: string;
  placeholder?: string;
}

export const M3SelectMenu: React.FC<M3SelectMenuProps> = ({
  value,
  options,
  onChange,
  minWidth,
  placeholder,
}) => {
  const uid = useId().replace(/:/g, '_');
  const anchorId = `m3_anchor_${uid}`;
  const menuRef = useRef<(HTMLElement & { open: boolean }) | null>(null);

  const selectedLabel = options.find((o) => o.value === value)?.label ?? placeholder ?? value;

  return (
    <div className="relative inline-block">
      <md-outlined-button
        id={anchorId}
        style={minWidth ? { minWidth } : undefined}
        onClick={(e: React.MouseEvent<HTMLElement>) => {
          e.currentTarget.blur();
          if (menuRef.current) {
            menuRef.current.open = !menuRef.current.open;
          }
        }}
      >
        <span className="inline-flex items-center gap-2 pl-2.5 pr-1 text-xs font-semibold">
          <span>{selectedLabel}</span>
          <ChevronDown className="w-3.5 h-3.5 opacity-75 shrink-0" />
        </span>
      </md-outlined-button>

      <md-menu ref={menuRef} anchor={anchorId} positioning="popover">
        {options.map((opt) => (
          <md-menu-item
            key={opt.value}
            selected={opt.value === value || undefined}
            onClick={() => onChange(opt.value)}
          >
            <div slot="headline" className="flex items-center justify-between gap-3">
              <span>{opt.label}</span>
              {opt.value === value && <Check className="w-3.5 h-3.5 opacity-80" />}
            </div>
          </md-menu-item>
        ))}
      </md-menu>
    </div>
  );
};
