import React, { useEffect, useMemo, useRef, useState } from 'react';
import { Play } from 'lucide-react';
import type { ScoreNote, SongData } from '../types';

interface MeasureCol {
  tOn: number;
  rh: ScoreNote[];
  lh: ScoreNote[];
}

interface MeasureRowProps {
  mNum: number;
  cols: MeasureCol[];
  mStart: number;
  chords: string[];
  lyricValue: string;
  isCurrent: boolean;
  isPlaying: boolean;
  showNoteNames: boolean;
  showLyrics: boolean;
  listRef: React.RefObject<HTMLDivElement | null>;
  onJumpToMs: (ms: number) => void;
  onLyricEdit: (mNum: number, text: string) => void;
}

const MeasureRow: React.FC<MeasureRowProps> = React.memo(
  ({
    mNum,
    cols,
    mStart,
    chords,
    lyricValue,
    isCurrent,
    isPlaying,
    showNoteNames,
    showLyrics,
    listRef,
    onJumpToMs,
    onLyricEdit,
  }) => {
    const rowRef = useRef<HTMLDivElement | null>(null);

    useEffect(() => {
      const container = listRef.current;
      const row = rowRef.current;
      if (isCurrent && isPlaying && container && row) {
        const cRect = container.getBoundingClientRect();
        const rRect = row.getBoundingClientRect();
        const targetTop =
          container.scrollTop +
          (rRect.top - cRect.top) -
          (container.clientHeight - rRect.height) / 2;
        container.scrollTo({ top: Math.max(0, targetTop), behavior: 'smooth' });
      }
    }, [isCurrent, isPlaying, listRef]);

    return (
      <div
        ref={rowRef}
        className="rounded-2xl px-3.5 py-2.5 border transition-colors flex flex-col gap-2"
        style={{
          background: isCurrent ? 'var(--md-surface-container)' : 'var(--md-surface)',
          borderColor: isCurrent ? 'var(--md-primary)' : 'var(--md-outline-variant)',
          borderLeftWidth: isCurrent ? '4px' : '1px',
        }}
      >
        {/* Measure number + Chords */}
        <div className="flex items-center justify-between gap-2">
          <button
            type="button"
            onClick={() => onJumpToMs(mStart)}
            className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full text-xs font-bold cursor-pointer transition-opacity hover:opacity-85"
            style={{
              background: isCurrent ? 'var(--md-primary)' : 'var(--md-surface-low)',
              color: isCurrent ? 'var(--md-on-primary)' : 'var(--md-on-surface-variant)',
            }}
            title={`Phát từ ô nhịp ${mNum}`}
          >
            <Play className="w-3 h-3" />
            Ô {mNum}
          </button>
          {chords.length > 0 && (
            <span
              className="font-mono-key text-[11px] font-semibold px-2.5 py-0.5 rounded-full"
              style={{
                background: 'var(--md-chord-bg, var(--md-secondary-container))',
                color: 'var(--md-chord-fg, var(--md-on-secondary-container))',
              }}
            >
              {chords.join(' → ')}
            </span>
          )}
        </div>

        {/* Lyric line + Notes stream */}
        <div className="flex-1 min-w-0 flex flex-col gap-2">
          {showLyrics && (
            <div
              contentEditable
              suppressContentEditableWarning
              onBlur={(e) => onLyricEdit(mNum, e.currentTarget.textContent ?? '')}
              className={`px-2.5 py-1 rounded-lg outline-none focus:ring-1 min-h-[28px] transition-opacity ${
                isCurrent ? 'text-base font-semibold opacity-100' : 'text-sm font-medium opacity-75'
              }`}
              style={{
                background: 'var(--md-surface-low)',
                color: 'var(--md-on-surface)',
              }}
            >
              {lyricValue}
            </div>
          )}

          <div className="flex flex-wrap gap-x-2 gap-y-2 flex-1">
            {cols.map((col, idx) => (
              <div key={idx} className="flex flex-col items-center gap-1.5 px-1.5 py-1 rounded-xl shrink-0">
                <div className="min-h-[24px] flex items-center gap-0.5">
                  {col.rh.map((n, ni) => (
                    <span
                      key={ni}
                      className="font-mono-key text-[11px] font-semibold px-2 py-0.5 rounded-md"
                      style={{
                        background: 'var(--md-primary-container)',
                        color: 'var(--md-on-primary-container)',
                      }}
                    >
                      {n.keyLabel}
                      {showNoteNames && (
                        <span className="text-[9px] opacity-70 ml-1 font-sans">{n.noteName}</span>
                      )}
                    </span>
                  ))}
                </div>
                <div className="min-h-[24px] flex items-center gap-0.5">
                  {col.lh.map((n, ni) => (
                    <span
                      key={ni}
                      className="font-mono-key text-[11px] font-semibold px-2 py-0.5 rounded-md"
                      style={{
                        background: 'var(--md-tertiary-container)',
                        color: 'var(--md-on-tertiary-container)',
                      }}
                    >
                      {n.keyLabel}
                      {showNoteNames && (
                        <span className="text-[9px] opacity-70 ml-1 font-sans">{n.noteName}</span>
                      )}
                    </span>
                  ))}
                </div>
              </div>
            ))}
          </div>
        </div>
      </div>
    );
  }
);

interface MeasureGuideProps {
  song: SongData;
  currentMeasure: number;
  isPlaying: boolean;
  showNoteNames: boolean;
  showLyrics: boolean;
  onJumpToMs: (ms: number) => void;
}

export const MeasureGuide: React.FC<MeasureGuideProps> = React.memo(
  ({ song, currentMeasure, isPlaying, showNoteNames, showLyrics, onJumpToMs }) => {
    const storageKey = `eop_web_lyrics::${song.title}`;
    const [customLyrics, setCustomLyrics] = useState<Record<string, string>>({});
    const listRef = useRef<HTMLDivElement | null>(null);

    useEffect(() => {
      try {
        const raw = localStorage.getItem(storageKey);
        setCustomLyrics(raw ? JSON.parse(raw) : {});
      } catch {
        setCustomLyrics({});
      }
    }, [storageKey]);

    const measures = useMemo(() => {
      const byMeasure = new Map<number, ScoreNote[]>();
      for (const n of song.notes) {
        const list = byMeasure.get(n.measure);
        if (list) list.push(n);
        else byMeasure.set(n.measure, [n]);
      }
      return Array.from(byMeasure.entries())
        .sort((a, b) => a[0] - b[0])
        .map(([mNum, notes]) => {
          const cols: MeasureCol[] = [];
          for (const n of notes) {
            const last = cols[cols.length - 1];
            if (last && Math.abs(last.tOn - n.tOn) <= 25) {
              if (n.hand === 0) last.rh.push(n);
              else last.lh.push(n);
            } else {
              cols.push({
                tOn: n.tOn,
                rh: n.hand === 0 ? [n] : [],
                lh: n.hand === 1 ? [n] : [],
              });
            }
          }
          return {
            mNum,
            mStart: notes[0]?.tOn ?? 0,
            cols,
          };
        });
    }, [song.notes]);

    const handleLyricEdit = React.useCallback(
      (mNum: number, text: string) => {
        setCustomLyrics((prev) => {
          const next = { ...prev };
          const trimmed = text.trim();
          if (trimmed) next[String(mNum)] = trimmed;
          else delete next[String(mNum)];
          try {
            localStorage.setItem(storageKey, JSON.stringify(next));
          } catch {
            // ignore
          }
          return next;
        });
      },
      [storageKey]
    );

    return (
      <div ref={listRef} className="flex flex-col gap-2.5 flex-1 min-h-0 overflow-y-auto pr-1">
        {measures.map(({ mNum, mStart, cols }) => (
          <MeasureRow
            key={mNum}
            mNum={mNum}
            cols={cols}
            mStart={mStart}
            chords={song.measureChords[String(mNum)] ?? []}
            lyricValue={customLyrics[String(mNum)] ?? song.measureLyrics[String(mNum)] ?? ''}
            isCurrent={mNum === currentMeasure}
            isPlaying={isPlaying}
            showNoteNames={showNoteNames}
            showLyrics={showLyrics}
            listRef={listRef}
            onJumpToMs={onJumpToMs}
            onLyricEdit={handleLyricEdit}
          />
        ))}
      </div>
    );
  }
);
