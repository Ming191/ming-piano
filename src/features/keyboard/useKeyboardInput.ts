import { useEffect, useMemo } from 'react';
import { pianoClient } from '../../desktop/client';
import type { SongData } from '../../desktop/contracts';

import type { Report } from '../../app/notices';

const native = pianoClient.usesRawKeyboard();

export function useKeyboardInput(keymap: SongData['keymap'] | undefined, settingsOpen: boolean, report: Report) {
  const commands = useMemo(() => {
    const failed = (error: unknown) => report('inputFailed', error);
    return {
      press: (code: string) => void pianoClient.pcKeyDown(code).catch(failed),
      release: (code: string) => void pianoClient.pcKeyUp(code).catch(failed),
      noteOn: (midi: number, id: number) => void pianoClient.pianoNoteOn(midi, id).catch(failed),
      noteOff: (midi: number, id: number) => void pianoClient.pianoNoteOff(midi, id).catch(failed),
    };
  }, [report]);
  useEffect(() => {
    if (settingsOpen) return;
    const isNote = (e: KeyboardEvent) => e.code === 'Space' || !!keymap?.[e.code];
    const held = new Set<string>();
    const down = (e: KeyboardEvent) => {
      if (!isNote(e) || e.ctrlKey || e.metaKey || e.altKey || (e.code === 'Tab' && e.shiftKey)) return;
      e.preventDefault();
      if (!native && !e.repeat) {
        held.add(e.code);
        commands.press(e.code);
      }
    };
    const up = (e: KeyboardEvent) => {
      if (held.delete(e.code)) commands.release(e.code);
    };
    const release = () => {
      for (const code of held) commands.release(code);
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
  }, [commands, keymap, settingsOpen]);
  return commands;
}
