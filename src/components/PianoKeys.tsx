import React, { useMemo, useRef } from 'react';
import type { KeymapEntry } from '../types';
import { formatKeyLabel } from '../utils/keyFormat';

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
  showKeyLabels: boolean;
  attachedTop?: boolean;
  onNoteOn: (midi: number) => void;
  onNoteOff: (midi: number) => void;
}

export const PianoKeys: React.FC<PianoKeysProps> = React.memo(({
  startMidi = 36, // C2
  endMidi = 96,   // C7 (61 keys cleanly fits desktop width)
  activeMidis,
  keymap,
  showKeyLabels,
  attachedTop = false,
  onNoteOn,
  onNoteOff,
}) => {
  const pointerDownRef = useRef(false);

  const keyLabelByMidi = useMemo(() => {
    const map = new Map<number, string>();
    for (const entry of Object.values(keymap)) {
      if (!map.has(entry.midi)) {
        map.set(entry.midi, formatKeyLabel(entry.keyLabel));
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
      onPointerUp={() => {
        pointerDownRef.current = false;
      }}
      onPointerLeave={() => {
        pointerDownRef.current = false;
      }}
    >
      <div className="relative h-40 min-w-[780px] select-none">
        {/* White Keys */}
        <div className="flex h-full gap-[2px]">
          {whites.map((midi) => {
            const activeRole = activeMidis.get(midi);
            const pcKey = keyLabelByMidi.get(midi);
            const isC = midi % 12 === 0;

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
                onPointerDown={(e) => {
                  e.preventDefault();
                  pointerDownRef.current = true;
                  onNoteOn(midi);
                }}
                onPointerEnter={() => {
                  if (pointerDownRef.current) onNoteOn(midi);
                }}
                onPointerUp={() => onNoteOff(midi)}
                  onPointerCancel={() => {
                    pointerDownRef.current = false;
                    onNoteOff(midi);
                  }}
                onPointerLeave={() => onNoteOff(midi)}
                style={{
                  background: bg,
                  color: textColor,
                  borderColor: 'var(--md-outline-variant)',
                  transform: activeRole ? 'translate3d(0, 2px, 0)' : 'translate3d(0, 0, 0)',
                  transition: activeRole ? 'none' : 'transform 70ms ease-out',
                }}
                className="flex-1 h-full rounded-b-xl border flex flex-col justify-end items-center pb-2 cursor-pointer shadow-xs"
              >
                {showKeyLabels && pcKey && (
                  <span className="font-mono-key text-[10px] font-bold opacity-85 mb-0.5">
                    {pcKey}
                  </span>
                )}
                <span className={`text-[9px] ${isC ? 'font-bold' : 'opacity-55'}`}>
                  {midiLabel(midi)}
                </span>
              </div>
            );
          })}
        </div>

        {/* Black Keys */}
        {blacks.map(({ midi, whiteIndex }) => {
          const activeRole = activeMidis.get(midi);
          const pcKey = keyLabelByMidi.get(midi);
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
              onPointerDown={(e) => {
                e.preventDefault();
                e.stopPropagation();
                pointerDownRef.current = true;
                onNoteOn(midi);
              }}
              onPointerEnter={() => {
                if (pointerDownRef.current) onNoteOn(midi);
              }}
              onPointerUp={() => onNoteOff(midi)}
              onPointerCancel={() => {
                pointerDownRef.current = false;
                onNoteOff(midi);
              }}
              onPointerLeave={() => onNoteOff(midi)}
              style={{
                left: `${leftPct}%`,
                width: `${widthPct}%`,
                background: bg,
                transform: activeRole ? 'translate3d(0, 2px, 0)' : 'translate3d(0, 0, 0)',
                transition: activeRole ? 'none' : 'transform 70ms ease-out',
              }}
              className="absolute top-0 h-[62%] rounded-b-lg z-10 flex flex-col justify-end items-center pb-1.5 cursor-pointer shadow-md text-white"
              title={midiLabel(midi)}
            >
              {showKeyLabels && pcKey && (
                <span className="font-mono-key text-[9px] font-semibold opacity-90">
                  {pcKey}
                </span>
              )}
            </div>
          );
        })}
      </div>
    </div>
  );
});
