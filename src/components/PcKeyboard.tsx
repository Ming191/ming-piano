import React from 'react';
import type { KeymapEntry, LayoutMode } from '../types';

interface KeyDef {
  code: string;
  label: string;
  w?: number;
  spacer?: boolean;
  colSpan?: number;
  rowSpan?: number;
}

const MAIN_ROWS: KeyDef[][] = [
  [
    { code: 'Escape', label: 'Esc', w: 1 },
    { code: '_sp_esc', label: '', w: 1, spacer: true },
    { code: 'F1', label: 'F1', w: 1 },
    { code: 'F2', label: 'F2', w: 1 },
    { code: 'F3', label: 'F3', w: 1 },
    { code: 'F4', label: 'F4', w: 1 },
    { code: '_sp_f4', label: '', w: 0.5, spacer: true },
    { code: 'F5', label: 'F5', w: 1 },
    { code: 'F6', label: 'F6', w: 1 },
    { code: 'F7', label: 'F7', w: 1 },
    { code: 'F8', label: 'F8', w: 1 },
    { code: '_sp_f8', label: '', w: 0.5, spacer: true },
    { code: 'F9', label: 'F9', w: 1 },
    { code: 'F10', label: 'F10', w: 1 },
    { code: 'F11', label: 'F11', w: 1 },
    { code: 'F12', label: 'F12', w: 1 },
  ],
  [
    { code: 'Backquote', label: '~', w: 1 },
    { code: 'Digit1', label: '1', w: 1 },
    { code: 'Digit2', label: '2', w: 1 },
    { code: 'Digit3', label: '3', w: 1 },
    { code: 'Digit4', label: '4', w: 1 },
    { code: 'Digit5', label: '5', w: 1 },
    { code: 'Digit6', label: '6', w: 1 },
    { code: 'Digit7', label: '7', w: 1 },
    { code: 'Digit8', label: '8', w: 1 },
    { code: 'Digit9', label: '9', w: 1 },
    { code: 'Digit0', label: '0', w: 1 },
    { code: 'Minus', label: '-', w: 1 },
    { code: 'Equal', label: '=', w: 1 },
    { code: 'Backspace', label: 'Bksp', w: 2 },
  ],
  [
    { code: 'Tab', label: 'Tab', w: 1.5 },
    { code: 'KeyQ', label: 'Q', w: 1 },
    { code: 'KeyW', label: 'W', w: 1 },
    { code: 'KeyE', label: 'E', w: 1 },
    { code: 'KeyR', label: 'R', w: 1 },
    { code: 'KeyT', label: 'T', w: 1 },
    { code: 'KeyY', label: 'Y', w: 1 },
    { code: 'KeyU', label: 'U', w: 1 },
    { code: 'KeyI', label: 'I', w: 1 },
    { code: 'KeyO', label: 'O', w: 1 },
    { code: 'KeyP', label: 'P', w: 1 },
    { code: 'BracketLeft', label: '[', w: 1 },
    { code: 'BracketRight', label: ']', w: 1 },
    { code: 'Backslash', label: '\\', w: 1.5 },
  ],
  [
    { code: 'CapsLock', label: 'Caps', w: 1.75 },
    { code: 'KeyA', label: 'A', w: 1 },
    { code: 'KeyS', label: 'S', w: 1 },
    { code: 'KeyD', label: 'D', w: 1 },
    { code: 'KeyF', label: 'F', w: 1 },
    { code: 'KeyG', label: 'G', w: 1 },
    { code: 'KeyH', label: 'H', w: 1 },
    { code: 'KeyJ', label: 'J', w: 1 },
    { code: 'KeyK', label: 'K', w: 1 },
    { code: 'KeyL', label: 'L', w: 1 },
    { code: 'Semicolon', label: ';', w: 1 },
    { code: 'Quote', label: "'", w: 1 },
    { code: 'Enter', label: 'Enter', w: 2.25 },
  ],
  [
    { code: 'ShiftLeft', label: 'Shift', w: 2.25 },
    { code: 'KeyZ', label: 'Z', w: 1 },
    { code: 'KeyX', label: 'X', w: 1 },
    { code: 'KeyC', label: 'C', w: 1 },
    { code: 'KeyV', label: 'V', w: 1 },
    { code: 'KeyB', label: 'B', w: 1 },
    { code: 'KeyN', label: 'N', w: 1 },
    { code: 'KeyM', label: 'M', w: 1 },
    { code: 'Comma', label: ',', w: 1 },
    { code: 'Period', label: '.', w: 1 },
    { code: 'Slash', label: '/', w: 1 },
    { code: 'ShiftRight', label: 'Shift', w: 2.75 },
  ],
  [
    { code: 'ControlLeft', label: 'Ctrl', w: 1.25 },
    { code: 'MetaLeft', label: 'Win', w: 1.25 },
    { code: 'AltLeft', label: 'Alt', w: 1.25 },
    { code: 'Space', label: 'Space', w: 6.25 },
    { code: 'AltRight', label: 'Alt', w: 1.25 },
    { code: 'MetaRight', label: 'Win', w: 1.25 },
    { code: 'ContextMenu', label: 'App', w: 1.25 },
    { code: 'ControlRight', label: 'Ctrl', w: 1.25 },
  ],
];

const NAV_TOP_ROWS: KeyDef[][] = [
  [
    { code: 'PrintScreen', label: 'PrtSc' },
    { code: 'ScrollLock', label: 'ScrLk' },
    { code: 'Pause', label: 'Pause' },
  ],
  [
    { code: 'Insert', label: 'Ins' },
    { code: 'Home', label: 'Home' },
    { code: 'PageUp', label: 'PgUp' },
  ],
  [
    { code: 'Delete', label: 'Del' },
    { code: 'End', label: 'End' },
    { code: 'PageDown', label: 'PgDn' },
  ],
];

const NUMPAD_KEYS: KeyDef[] = [
  { code: 'NumLock', label: 'Num' },
  { code: 'NumpadDivide', label: '/' },
  { code: 'NumpadMultiply', label: '*' },
  { code: 'NumpadSubtract', label: '-' },
  { code: 'Numpad7', label: '7' },
  { code: 'Numpad8', label: '8' },
  { code: 'Numpad9', label: '9' },
  { code: 'NumpadAdd', label: '+', rowSpan: 2 },
  { code: 'Numpad4', label: '4' },
  { code: 'Numpad5', label: '5' },
  { code: 'Numpad6', label: '6' },
  { code: 'Numpad1', label: '1' },
  { code: 'Numpad2', label: '2' },
  { code: 'Numpad3', label: '3' },
  { code: 'NumpadEnter', label: 'Ent', rowSpan: 2 },
  { code: 'Numpad0', label: '0', colSpan: 2 },
  { code: 'NumpadDecimal', label: '.' },
];

interface PcKeyboardProps {
  layout: LayoutMode;
  keymap: Record<string, KeymapEntry>;
  activeCodes: Set<string>;
  sustain: boolean;
  showNoteNames: boolean;
  onPressKey: (code: string, midi: number) => void;
  onReleaseKey: (code: string) => void;
}

export const PcKeyboard: React.FC<PcKeyboardProps> = React.memo(
  ({ layout, keymap, activeCodes, sustain, showNoteNames, onPressKey, onReleaseKey }) => {
    const renderKey = (k: KeyDef, extraStyle?: React.CSSProperties, extraClass = '') => {
      if (k.spacer) {
        return <div key={k.code} style={{ flex: k.w ?? 1 }} />;
      }

      const entry = keymap[k.code];
      const isSpace = k.code === 'Space';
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
          className={`h-11 rounded-xl border px-1 py-1 flex flex-col items-center ${entry && showNoteNames ? 'justify-between' : 'justify-center'} cursor-pointer disabled:cursor-default shadow-xs ${extraClass}`}
          title={entry ? `${k.label} → ${entry.noteName}` : k.label}
        >
          <span className="font-mono-key text-[11px] font-semibold leading-none">{k.label}</span>
          {entry && showNoteNames && (
            <span className="text-[10px] font-medium opacity-80 leading-none">{entry.noteName}</span>
          )}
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
              {renderKey({ code: 'ArrowUp', label: 'Up' })}
              <div />
            </div>
            {/* Arrow Left / Down / Right */}
            <div className="grid grid-cols-3 gap-1">
              {renderKey({ code: 'ArrowLeft', label: 'Left' })}
              {renderKey({ code: 'ArrowDown', label: 'Down' })}
              {renderKey({ code: 'ArrowRight', label: 'Right' })}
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
