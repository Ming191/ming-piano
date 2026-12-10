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
    let tabNoteDown = false;
    const releaseTab = () => {
      if (!tabNoteDown) return;
      tabNoteDown = false;
      void engineClient.pcKeyUp('Tab');
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (isTextEditable(e) || e.ctrlKey || e.metaKey || e.altKey) return;
      if (e.code === 'Tab' && (e.shiftKey || !(e.target instanceof HTMLElement && e.target.hasAttribute('data-piano-stage')))) return;

      e.preventDefault();
      if (e.repeat) return;
      if (e.code === 'Tab') tabNoteDown = true;
      void engineClient.pcKeyDown(e.code);
    };

    const onKeyUp = (e: KeyboardEvent) => {
      if (e.code === 'Tab') {
        if (tabNoteDown) e.preventDefault();
        releaseTab();
      } else if (!isTextEditable(e)) {
        e.preventDefault();
        void engineClient.pcKeyUp(e.code);
      }
    };

    window.addEventListener('keydown', onKeyDown, { capture: true });
    window.addEventListener('keyup', onKeyUp, { capture: true });
    window.addEventListener('blur', releaseTab);
    return () => {
      window.removeEventListener('keydown', onKeyDown, { capture: true });
      window.removeEventListener('keyup', onKeyUp, { capture: true });
      window.removeEventListener('blur', releaseTab);
      releaseTab();
    };
  }, []);
}
