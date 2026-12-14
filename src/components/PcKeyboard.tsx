import React from 'react';
import type { KeymapEntry, LabelMode, LayoutMode } from '../desktop/contracts';
import { formatPracticeLabel } from '../utils/keyFormat';
import { ARROWS, MAIN_ROWS, NAV_TOP_ROWS, NUMPAD_KEYS, type KeyDef } from '../features/keyboard/layout';

interface PcKeyboardProps {
  layout: LayoutMode;
  keymap: Record<string, KeymapEntry>;
  activeCodes: Set<string>;
  sustain: boolean;
  labelMode: LabelMode;
  onPressKey: (code: string, midi: number) => void;
  onReleaseKey: (code: string) => void;
}

export const PcKeyboard: React.FC<PcKeyboardProps> = React.memo(
  ({ layout, keymap, activeCodes, sustain, labelMode, onPressKey, onReleaseKey }) => {
    const renderKey = (k: KeyDef, extraStyle?: React.CSSProperties, extraClass = '') => {
      if (k.spacer) {
        return <div key={k.code} style={{ flex: k.w ?? 1 }} />;
      }

      const entry = keymap[k.code];
      const isSpace = k.code === 'Space';
      const label = formatPracticeLabel(labelMode, k.label, isSpace ? '' : entry?.noteName, '\n');
      const isActive = activeCodes.has(k.code) || (isSpace && sustain);
      const role = entry?.hand ?? 'none';

      let bg = 'var(--md-surface)';
      let color = 'var(--md-on-surface)';
      let border = 'var(--md-outline-variant)';
      let opacity = entry ? 1 : 0.45;

      if (isSpace) {
        opacity = 0.85;
        if (sustain) {
          bg = 'var(--md-secondary-container)';
          color = 'var(--md-on-secondary-container)';
          border = 'var(--md-primary)';
          opacity = 1;
        }
      } else if (role === 'rh') {
        bg = isActive ? 'var(--md-primary)' : 'var(--md-primary-container)';
        color = isActive ? 'var(--md-on-primary)' : 'var(--md-on-primary-container)';
        border = 'transparent';
      } else if (role === 'lh') {
        bg = isActive ? 'var(--md-tertiary)' : 'var(--md-tertiary-container)';
        color = isActive ? 'var(--md-on-tertiary)' : 'var(--md-on-tertiary-container)';
        border = 'transparent';
      } else if (role === 'both') {
        bg = isActive ? 'var(--md-secondary)' : 'var(--md-chord-bg, var(--md-secondary-container))';
        color = isActive ? 'var(--md-on-primary)' : 'var(--md-chord-fg, var(--md-on-secondary-container))';
        border = 'transparent';
      } else if (role === 'unused') {
        opacity = 0.68;
      }

      return (
        <button
          key={k.code}
          data-key-code={k.code}
          data-key-active={isActive}
          type="button"
          disabled={!entry}
          onPointerDown={(e) => {
            if (!entry) return;
            e.preventDefault();
            onPressKey(k.code, entry.midi);
          }}
          onPointerUp={() => entry && onReleaseKey(k.code)}
          onPointerCancel={() => entry && onReleaseKey(k.code)}
          onPointerLeave={() => entry && onReleaseKey(k.code)}
          style={{
            ...(k.w ? { flex: k.w } : {}),
            background: bg,
            color,
            borderColor: border,
            opacity,
            transform: isActive ? 'translate3d(0, 2px, 0) scale(0.96)' : 'translate3d(0, 0, 0)',
            transition: isActive ? 'none' : 'transform 70ms ease-out',
            ...extraStyle,
          }}
          className={`h-11 rounded-xl border px-1 py-1 flex items-center justify-center cursor-pointer disabled:cursor-default shadow-xs ${extraClass}`}
        >
          <span className="font-mono-key text-[11px] font-semibold leading-tight whitespace-pre-line">{label}</span>
        </button>
      );
    };

    return (
      <div
        className="rounded-3xl p-4 border overflow-x-auto"
        style={{
          background: 'var(--md-surface-low)',
          borderColor: 'var(--md-outline-variant)',
        }}
      >
        <div className={`flex items-start gap-3.5 mx-auto ${layout === 'tkl' ? 'min-w-[820px] max-w-[1060px]' : 'min-w-[980px]'}`}>
          {/* 1. Main 15u ANSI Alphanumeric + Function Cluster */}
          <div className="flex flex-col gap-1 flex-[15]">
            {MAIN_ROWS.map((row, rIdx) => (
              <div
                key={rIdx}
                className={`flex gap-1 ${rIdx === 0 ? 'mb-1.5' : ''}`}
              >
                {row.map((k) => renderKey(k))}
              </div>
            ))}
          </div>

          {/* 2. Navigation & Inverted-T Arrow Cluster (3u) */}
          <div className="flex flex-col gap-1 flex-[3]">
            {NAV_TOP_ROWS.map((row, rIdx) => (
              <div
                key={rIdx}
                className={`grid grid-cols-3 gap-1 ${rIdx === 0 ? 'mb-1.5' : ''}`}
              >
                {row.map((k) => renderKey(k))}
              </div>
            ))}
            {/* Empty spacer row aligned with CapsLock row */}
            <div className="h-11" />
            {/* Arrow Up centered on inverted-T */}
            <div className="grid grid-cols-3 gap-1">
              <div />
              {renderKey(ARROWS.up)}
              <div />
            </div>
            {/* Arrow Left / Down / Right */}
            <div className="grid grid-cols-3 gap-1">
              {renderKey(ARROWS.left)}
              {renderKey(ARROWS.down)}
              {renderKey(ARROWS.right)}
            </div>
          </div>

          {/* 3. Numpad Cluster (4u, Full 104 only) */}
          {layout === 'full' && (
            <div className="flex flex-col gap-1 flex-[4]">
              {/* Top row blank aligned with Function row */}
              <div className="h-11 mb-1.5" />
              <div className="grid grid-cols-4 grid-rows-5 gap-1">
                {NUMPAD_KEYS.map((k) =>
                  renderKey(
                    k,
                    {
                      ...(k.colSpan ? { gridColumn: `span ${k.colSpan} / span ${k.colSpan}` } : {}),
                      ...(k.rowSpan ? { gridRow: `span ${k.rowSpan} / span ${k.rowSpan}`, height: '100%' } : {}),
                    }
                  )
                )}
              </div>
            </div>
          )}
        </div>
      </div>
    );
  }
);
