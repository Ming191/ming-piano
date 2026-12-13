import { practiceLabels } from '../features/keyboard/layout';
import React, { useEffect, useMemo, useRef } from 'react';
import type { KeymapEntry, LabelMode } from '../desktop/contracts';
import { formatPracticeLabel } from '../utils/keyFormat';

const NOTE_NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'];
const BLACK_SET = new Set([1, 3, 6, 8, 10]);

function midiLabel(midi: number): string {
  return `${NOTE_NAMES[midi % 12]}${Math.floor(midi / 12) - 1}`;
}

interface PianoKeysProps {
  startMidi?: number;
  endMidi?: number;
  activeMidis: Map<number, 'rh' | 'lh' | 'user'>;
  keymap: Record<string, KeymapEntry>;
  labelMode: LabelMode;
  attachedTop?: boolean;
  onNoteOn: (midi: number, pointerId: number) => void;
  onNoteOff: (midi: number, pointerId: number) => void;
}

export const PianoKeys: React.FC<PianoKeysProps> = React.memo(({
  startMidi = 36, // C2
  endMidi = 96,   // C7 (61 keys cleanly fits desktop width)
  activeMidis,
  keymap,
  labelMode,
  attachedTop = false,
  onNoteOn,
  onNoteOff,
}) => {
  // Each finger owns its own note. Release the previous pitch before a slide.
  const pointers = useRef(new Map<number, number | null>());
  useEffect(() => {
    const held = pointers.current;
    const clear = () => {
      for (const [id, note] of held) if (note != null) onNoteOff(note, id);
      held.clear();
    };
    window.addEventListener('blur', clear);
    return () => {
      window.removeEventListener('blur', clear);
      clear();
    };
  }, [onNoteOff, keymap]);

  function release({ pointerId }: React.PointerEvent) {
    const pitch = pointers.current.get(pointerId);
    pointers.current.delete(pointerId);
    if (pitch != null) onNoteOff(pitch, pointerId);
  }

  function pointerEvents(midi: number) {
    function press(e: React.PointerEvent<HTMLDivElement>) {
      const id = e.pointerId;
      if (pointers.current.get(id) === midi) return;
      release(e);
      pointers.current.set(id, midi);
      onNoteOn(midi, id);
    }
    return {
      onPointerDown(e: React.PointerEvent<HTMLDivElement>) {
        e.preventDefault();
        // Touch normally captures the first target and hides enter/leave while sliding.
        if (e.currentTarget.hasPointerCapture(e.pointerId)) e.currentTarget.releasePointerCapture(e.pointerId);
        press(e);
      },
      onPointerEnter(e: React.PointerEvent<HTMLDivElement>) {
        if (pointers.current.has(e.pointerId)) press(e);
      },
      onPointerLeave(e: React.PointerEvent<HTMLDivElement>) {
        if (pointers.current.get(e.pointerId) !== midi) return;
        pointers.current.set(e.pointerId, null);
        onNoteOff(midi, e.pointerId);
      },
    };
  }

  const keyLabelByMidi = useMemo(() => {
    const map = new Map<number, string>();
    // Rust serializes a HashMap: prefer a key used in the score, then a stable physical key.
    const entries = Object.entries(keymap).sort(([, a], [, b]) =>
      Number(a.hand === 'unused') - Number(b.hand === 'unused') || a.scancode - b.scancode,
    );
    for (const [code, entry] of entries) {
      const label = practiceLabels.get(code);
      if (label && !map.has(entry.midi)) {
        map.set(entry.midi, label);
      }
    }
    return map;
  }, [keymap]);

  const { whites, blacks } = useMemo(() => {
    const wList: number[] = [];
    const bList: { midi: number; whiteIndex: number }[] = [];
    for (let m = startMidi; m <= endMidi; m++) {
      if (BLACK_SET.has(m % 12)) {
        bList.push({ midi: m, whiteIndex: wList.length - 1 });
      } else {
        wList.push(m);
      }
    }
    return { whites: wList, blacks: bList };
  }, [startMidi, endMidi]);

  const whiteWidthPct = 100 / whites.length;

  return (
    <div
      className={`${attachedTop ? 'rounded-b-3xl pt-0 pb-3 px-3 border border-t-0' : 'rounded-3xl p-3 border'} overflow-x-auto`}
      style={{
        background: 'var(--md-surface-low)',
        borderColor: 'var(--md-outline-variant)',
      }}
      onPointerUp={release}
      onPointerCancel={release}
      onPointerLeave={release}
    >
      <div className="relative h-40 min-w-[780px] select-none touch-none">
        {/* White Keys */}
        <div className="flex h-full gap-[2px]">
          {whites.map((midi) => {
            const activeRole = activeMidis.get(midi);
            const pitch = midiLabel(midi);
            const label = formatPracticeLabel(labelMode, keyLabelByMidi.get(midi), pitch, '\n');

            let bg = '#ffffff';
            let textColor = '#45464f';
            if (activeRole === 'lh') {
              bg = 'var(--md-tertiary-container)';
              textColor = 'var(--md-on-tertiary-container)';
            } else if (activeRole === 'rh' || activeRole === 'user') {
              bg = 'var(--md-primary-container)';
              textColor = 'var(--md-on-primary-container)';
            }

            return (
              <div
                key={midi}
                {...pointerEvents(midi)}
                style={{
                  background: bg,
                  color: textColor,
                  borderColor: 'var(--md-outline-variant)',
                  transform: activeRole ? 'translate3d(0, 2px, 0)' : 'translate3d(0, 0, 0)',
                  transition: activeRole ? 'none' : 'transform 70ms ease-out',
                }}
                className="flex-1 h-full rounded-b-xl border flex flex-col justify-end items-center pb-2 cursor-pointer shadow-xs"
                data-pitch={pitch}
              >
                <span className="font-mono-key text-[10px] font-semibold leading-tight whitespace-pre-line">{label}</span>
              </div>
            );
          })}
        </div>

        {/* Black Keys */}
        {blacks.map(({ midi, whiteIndex }) => {
          const activeRole = activeMidis.get(midi);
          const pitch = midiLabel(midi);
          const label = formatPracticeLabel(labelMode, keyLabelByMidi.get(midi), pitch);
          const leftPct = (whiteIndex + 0.68) * whiteWidthPct;
          const widthPct = whiteWidthPct * 0.64;

          let bg = '#1f2029';
          if (activeRole === 'lh') {
            bg = 'var(--md-tertiary)';
          } else if (activeRole === 'rh' || activeRole === 'user') {
            bg = 'var(--md-primary)';
          }

          return (
            <div
              key={midi}
              {...pointerEvents(midi)}
              style={{
                left: `${leftPct}%`,
                width: `${widthPct}%`,
                background: bg,
                transform: activeRole ? 'translate3d(0, 2px, 0)' : 'translate3d(0, 0, 0)',
                transition: activeRole ? 'none' : 'transform 70ms ease-out',
              }}
              className="absolute top-0 h-[62%] rounded-b-lg z-10 flex flex-col justify-end items-center pb-1.5 cursor-pointer shadow-md text-white"
              data-pitch={pitch}
            >
              <span className="font-mono-key text-[9px] font-semibold leading-none whitespace-nowrap [writing-mode:vertical-rl]">{label}</span>
            </div>
          );
        })}
      </div>
    </div>
  );
});
