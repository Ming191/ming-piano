export interface KeyDef {
  code: string;
  label: string;
  cue?: string;
  w?: number;
  spacer?: boolean;
  colSpan?: number;
  rowSpan?: number;
}

export const MAIN_ROWS: KeyDef[][] = [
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
    { code: 'ShiftLeft', label: 'Shift', cue: 'LShift', w: 2.25 },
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
    { code: 'ShiftRight', label: 'Shift', cue: 'RShift', w: 2.75 },
  ],
  [
    { code: 'ControlLeft', label: 'Ctrl', cue: 'LCtrl', w: 1.25 },
    { code: 'MetaLeft', label: 'Win', cue: 'LWin', w: 1.25 },
    { code: 'AltLeft', label: 'Alt', cue: 'LAlt', w: 1.25 },
    { code: 'Space', label: 'Space', w: 6.25 },
    { code: 'AltRight', label: 'Alt', cue: 'RAlt', w: 1.25 },
    { code: 'MetaRight', label: 'Win', cue: 'RWin', w: 1.25 },
    { code: 'ContextMenu', label: 'App', w: 1.25 },
    { code: 'ControlRight', label: 'Ctrl', cue: 'RCtrl', w: 1.25 },
  ],
];

export const NAV_TOP_ROWS: KeyDef[][] = [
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

export const NUMPAD_KEYS: KeyDef[] = [
  { code: 'NumLock', label: 'Num', cue: 'NumLk' },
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

export const ARROWS = {
  up: { code: 'ArrowUp', label: 'Up' },
  left: { code: 'ArrowLeft', label: 'Left' },
  down: { code: 'ArrowDown', label: 'Down' },
  right: { code: 'ArrowRight', label: 'Right' },
};

// Outside the keyboard, position no longer disambiguates e.g. 7 and Num7.
const keys: KeyDef[] = [...MAIN_ROWS.flat(), ...NAV_TOP_ROWS.flat(), ...Object.values(ARROWS), ...NUMPAD_KEYS];
export const practiceLabels = new Map(keys
  .filter(key => !key.spacer && key.code !== 'Space')
  .map(({ code, label, cue }) => [code, code.startsWith('Numpad') ? 'Num' + label : cue ?? label]));
