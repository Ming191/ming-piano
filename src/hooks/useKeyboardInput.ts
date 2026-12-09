import { useEffect } from 'react';
import { engineClient } from '../bridge/engineClient';

const TEXT_INPUT_TAGS = new Set(['TEXTAREA', 'SELECT']);

function isTextEditable(e: KeyboardEvent): boolean {
  const target = e.target as HTMLElement | null;
  if (!target) return false;
  if (TEXT_INPUT_TAGS.has(target.tagName)) return true;
  if (target.tagName === 'INPUT') {
    const type = (target as HTMLInputElement).type;
    return type !== 'range' && type !== 'button' && type !== 'checkbox';
  }
  return target.isContentEditable;
}

export function useKeyboardInput() {
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (isTextEditable(e)) return;
      if (e.ctrlKey || e.metaKey || e.altKey) return;

      // Always prevent WebView / slider default actions (PageUp, PageDown, Home, End, Arrows, Space, Tab)
      e.preventDefault();
      if (e.repeat) return;
      void engineClient.pcKeyDown(e.code);
    };

    const onKeyUp = (e: KeyboardEvent) => {
      if (isTextEditable(e)) return;
      e.preventDefault();
      void engineClient.pcKeyUp(e.code);
    };

    window.addEventListener('keydown', onKeyDown, { capture: true });
    window.addEventListener('keyup', onKeyUp, { capture: true });
    return () => {
      window.removeEventListener('keydown', onKeyDown, { capture: true });
      window.removeEventListener('keyup', onKeyUp, { capture: true });
    };
  }, []);
}
