import { useEffect } from 'react';
import { engineClient } from '../bridge/engineClient';
import type { SongData } from '../types';

const native = navigator.userAgent.includes('Windows') && '__TAURI_INTERNALS__' in window;

export function useKeyboardInput(keymap: SongData['keymap'] | undefined) {
  useEffect(() => {
    const isNote = (e: KeyboardEvent) => e.code === 'Space' || !!keymap?.[e.code];
    const held = new Set<string>();
    const down = (e: KeyboardEvent) => {
      if (!isNote(e) || e.ctrlKey || e.metaKey || e.altKey || (e.code === 'Tab' && e.shiftKey)) return;
      e.preventDefault();
      if (!native && !e.repeat) {
        held.add(e.code);
        void engineClient.pcKeyDown(e.code);
      }
    };
    const up = (e: KeyboardEvent) => {
      if (held.delete(e.code)) void engineClient.pcKeyUp(e.code);
    };
    const release = () => {
      for (const code of held) void engineClient.pcKeyUp(code);
      held.clear();
    };
    // Windows handles note input in Rust. Cancel browser defaults for mapped keys only.
    window.addEventListener('keydown', down, true);
    window.addEventListener('keyup', up, true);
    window.addEventListener('blur', release);
    return () => {
      window.removeEventListener('keydown', down, true);
      window.removeEventListener('keyup', up, true);
      window.removeEventListener('blur', release);
      release();
    };
  }, [keymap]);
}
