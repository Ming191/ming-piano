import { useCallback, useEffect, useRef, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { pianoEngine } from '../audio/pianoEngine';
import { debugLog } from '../utils/debugLog';
import type { SongData } from '../types';

interface UseKeyboardInputOptions {
  song: SongData | null;
  transpose: number;
  alwaysSustain: boolean;
  onAudioReady: (ready: boolean) => void;
}

export function useKeyboardInput({ song, transpose, alwaysSustain, onAudioReady }: UseKeyboardInputOptions) {
  const [spaceHeld, setSpaceHeld] = useState(false);
  const sustain = alwaysSustain || spaceHeld;

  useEffect(() => {
    pianoEngine.setSustain(sustain);
  }, [sustain]);
  const [userCodes, setUserCodes] = useState<Set<string>>(new Set());
  const [userMidis, setUserMidis] = useState<Set<number>>(new Set());

  const userCodesRef = useRef<Set<string>>(new Set());
  const mouseMidisRef = useRef<Set<number>>(new Set());

  const handlePressPcKey = useCallback(
    (code: string, rawMidi: number) => {
      void pianoEngine.ensureReady(onAudioReady);
      const midi = Math.max(21, Math.min(108, rawMidi + transpose));
      const role = song?.keymap[code]?.hand;
      const vel = role === 'lh' ? 76 : 86;
      userCodesRef.current.add(code);
      debugLog.log('input', 'pressKey', `code=${code} midi=${midi} vel=${vel}`);
      pianoEngine.noteOn(`key_${code}`, midi, vel);
      setUserCodes((prev) => new Set(prev).add(code));
      setUserMidis((prev) => new Set(prev).add(midi));
    },
    [song, transpose, onAudioReady]
  );

  const handleReleasePcKey = useCallback(
    (code: string) => {
      if (!userCodesRef.current.has(code)) return;
      userCodesRef.current.delete(code);
      debugLog.log('input', 'releaseKey', `code=${code}`);
      pianoEngine.noteOff(`key_${code}`);
      setUserCodes((prev) => {
        if (!prev.has(code)) return prev;
        const next = new Set(prev);
        next.delete(code);
        return next;
      });
      if (song?.keymap[code]) {
        const midi = Math.max(21, Math.min(108, song.keymap[code].midi + transpose));
        setUserMidis((prev) => {
          if (!prev.has(midi)) return prev;
          const next = new Set(prev);
          next.delete(midi);
          return next;
        });
      }
    },
    [song, transpose]
  );

  const handleMouseNoteOn = useCallback(
    (midi: number) => {
      void pianoEngine.ensureReady(onAudioReady);
      const m = Math.max(21, Math.min(108, midi + transpose));
      mouseMidisRef.current.add(midi);
      debugLog.log('input', 'pianoClick', `midi=${m}`);
      pianoEngine.noteOn(`mouse_${midi}`, m, 86);
      setUserMidis((prev) => new Set(prev).add(m));
    },
    [transpose, onAudioReady]
  );

  const handleMouseNoteOff = useCallback(
    (midi: number) => {
      if (!mouseMidisRef.current.has(midi)) return;
      mouseMidisRef.current.delete(midi);
      const m = Math.max(21, Math.min(108, midi + transpose));
      pianoEngine.noteOff(`mouse_${midi}`);
      setUserMidis((prev) => {
        if (!prev.has(m)) return prev;
        const next = new Set(prev);
        next.delete(m);
        return next;
      });
    },
    [transpose]
  );

  useEffect(() => {
    const LOCKED_CODES = new Set([
      'Space', 'Tab', 'Backspace', 'Enter', 'Escape',
      'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight',
      'PageUp', 'PageDown', 'Home', 'End', 'Insert', 'Delete',
      'PrintScreen', 'ScrollLock', 'Pause', 'ContextMenu',
      'AltLeft', 'AltRight',
      'F1', 'F2', 'F3', 'F4', 'F5', 'F6', 'F7', 'F8', 'F9', 'F10', 'F11', 'F12',
      'F13', 'F14', 'F15',
    ]);

    const bridgeDownRef = new Set<string>();
    let ws: WebSocket | null = null;
    let unlistenTauri: (() => void) | null = null;
    let disposed = false;

    if (typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window) {
      void listen<{ kind: 'down' | 'up'; code: string }>('native-key', (ev) => {
        const msg = ev.payload;
        const entry = song?.keymap[msg.code];
        if (!entry) return;
        if (msg.kind === 'down') {
          bridgeDownRef.add(msg.code);
          handlePressPcKey(msg.code, entry.midi);
        } else {
          bridgeDownRef.delete(msg.code);
          handleReleasePcKey(msg.code);
        }
      }).then((fn) => {
        if (disposed) fn();
        else unlistenTauri = fn;
      });
    } else {
      try {
        ws = new WebSocket('ws://127.0.0.1:5174');
        ws.onopen = () => {
          debugLog.log('info', 'Win32Bridge', 'connected (0ms PrtSc/ScrLk/Pause active)');
        };
        ws.onmessage = (ev) => {
          try {
            const msg = JSON.parse(String(ev.data)) as { type: 'down' | 'up'; code: string };
            const entry = song?.keymap[msg.code];
            if (!entry) return;
            if (msg.type === 'down') {
              bridgeDownRef.add(msg.code);
              handlePressPcKey(msg.code, entry.midi);
            } else if (msg.type === 'up') {
              bridgeDownRef.delete(msg.code);
              handleReleasePcKey(msg.code);
            }
          } catch {
            // ignore
          }
        };
      } catch {
        // ignore
      }
    }

    const resolveCode = (e: KeyboardEvent): string => {
      if (e.code === 'F13') return 'PrintScreen';
      if (e.code === 'F14') return 'ScrollLock';
      if (e.code === 'F15') return 'Pause';
      if (e.code) return e.code;
      if (e.key === 'PrintScreen' || e.keyCode === 44) return 'PrintScreen';
      if (e.key === 'ScrollLock' || e.keyCode === 145) return 'ScrollLock';
      if (e.key === 'Pause' || e.keyCode === 19) return 'Pause';
      return '';
    };

    const onKeyDown = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      if (target && target.isContentEditable) {
        debugLog.log('warn', 'keydown-skip', `code=${e.code} (editing lyric)`);
        return;
      }
      const code = resolveCode(e);
      if (LOCKED_CODES.has(code)) {
        e.preventDefault();
        e.stopPropagation();
      }
      if (bridgeDownRef.has(code)) {
        return;
      }
      if (e.repeat) return;
      if (code === 'Space') {
        setSpaceHeld(true);
        return;
      }
      const entry = song?.keymap[code];
      if (entry) {
        e.preventDefault();
        handlePressPcKey(code, entry.midi);
      } else {
        debugLog.log('warn', 'keydown-unmapped', `code=${e.code} key=${e.key} keyCode=${e.keyCode}`);
      }
    };
    const onKeyUp = (e: KeyboardEvent) => {
      const target = e.target as HTMLElement | null;
      if (target && target.isContentEditable) return;
      const code = resolveCode(e);
      if (LOCKED_CODES.has(code)) {
        e.preventDefault();
        e.stopPropagation();
      }
      if (bridgeDownRef.has(code)) {
        return;
      }
      if (code === 'Space') {
        setSpaceHeld(false);
        return;
      }
      const entry = song?.keymap[code];
      if (entry) {
        if (!userCodesRef.current.has(code) && (code === 'PrintScreen' || code === 'Pause' || code === 'ScrollLock')) {
          debugLog.log('input', 'keyup-fallback', `code=${code} (swallowed keydown)`);
          handlePressPcKey(code, entry.midi);
          window.setTimeout(() => handleReleasePcKey(code), 180);
          return;
        }
        handleReleasePcKey(code);
      }
    };
    const onBlur = () => {
      userCodesRef.current.clear();
      mouseMidisRef.current.clear();
      setSpaceHeld(false);
      setUserCodes(new Set());
      setUserMidis(new Set());
    };
    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('keyup', onKeyUp);
    window.addEventListener('blur', onBlur);
    return () => {
      disposed = true;
      unlistenTauri?.();
      ws?.close();
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('keyup', onKeyUp);
      window.removeEventListener('blur', onBlur);
    };
  }, [song, handlePressPcKey, handleReleasePcKey]);

  return {
    sustain,
    userCodes,
    userMidis,
    handlePressPcKey,
    handleReleasePcKey,
    handleMouseNoteOn,
    handleMouseNoteOff,
  };
}
