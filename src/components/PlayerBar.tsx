import React from 'react';
import { motion } from 'framer-motion';
import { Minus, Pause, Play, Plus, Volume2 } from 'lucide-react';
import { M3SelectMenu } from './M3SelectMenu';
import type { I18nStrings } from '../i18n';

function formatTime(ms: number): string {
  const totalSec = Math.max(0, Math.floor(ms / 1000));
  const m = Math.floor(totalSec / 60);
  const s = totalSec % 60;
  return `${m}:${s.toString().padStart(2, '0')}`;
}

interface PlayerBarProps {
  isPlaying: boolean;
  onTogglePlay: () => void;
  currentMs: number;
  totalDurationMs: number;
  onSeek: (ms: number) => void;
  speed: number;
  onChangeSpeed: (speed: number) => void;
  transpose: number;
  onChangeTranspose: (next: number) => void;
  volume: number;
  onChangeVolume: (vol: number) => void;
  currentMeasure: number;
  currentChords: string[];
  upcomingCue: string[];
  t: I18nStrings;
}

export const PlayerBar: React.FC<PlayerBarProps> = ({
  isPlaying,
  onTogglePlay,
  currentMs,
  totalDurationMs,
  onSeek,
  speed,
  onChangeSpeed,
  transpose,
  onChangeTranspose,
  volume,
  onChangeVolume,
  currentMeasure,
  currentChords,
  upcomingCue,
  t,
}) => {
  return (
    <footer
      className="shrink-0 px-5 py-2.5 border-t flex flex-col gap-2"
      style={{
        background: 'var(--md-surface-low)',
        borderColor: 'var(--md-outline-variant)',
      }}
    >
      <div className="flex flex-wrap items-center justify-between gap-4">
        <div className="shrink-0">
          <md-filled-button
            onClick={(e: React.MouseEvent<HTMLElement>) => {
              e.currentTarget.blur();
              onTogglePlay();
            }}
            style={{ minWidth: '124px' }}
          >
            {isPlaying ? <Pause slot="icon" className="w-4 h-4" /> : <Play slot="icon" className="w-4 h-4" />}
            <span>{isPlaying ? t.pause : t.play}</span>
          </md-filled-button>
        </div>

        <div className="flex items-center gap-2 flex-1 min-w-[240px]">
          <span className="font-mono-key text-xs font-semibold w-10 text-right tabular-nums">
            {formatTime(currentMs)}
          </span>
          <md-slider
            min={0}
            max={Math.max(1000, Math.round(totalDurationMs))}
            value={Math.min(Math.round(currentMs), Math.round(totalDurationMs))}
            className="flex-1"
            onPointerUp={(e: React.PointerEvent<HTMLElement>) => {
              e.currentTarget.blur();
            }}
            onInput={(e: React.FormEvent<HTMLElement>) => {
              const v = Number((e.currentTarget as HTMLInputElement).value);
              if (!Number.isNaN(v)) onSeek(v);
            }}
          />
          <span className="font-mono-key text-xs opacity-70 w-10 tabular-nums">
            {formatTime(totalDurationMs)}
          </span>
        </div>

        <div className="flex items-center gap-3 shrink-0">
          <M3SelectMenu
            value={String(speed)}
            options={[0.5, 0.75, 1, 1.25, 1.5].map((s) => ({
              value: String(s),
              label: `${s.toFixed(s === 1 ? 1 : 2).replace(/\.00$/, '.0')}x`,
            }))}
            onChange={(val) => onChangeSpeed(Number(val))}
          />

          <div className="flex items-center gap-1 text-xs">
            <span className="opacity-70 mr-0.5">Pitch</span>
            <md-icon-button
              onClick={() => onChangeTranspose(Math.max(-12, transpose - 1))}
              title={t.pitchDecrease}
            >
              <Minus className="w-3.5 h-3.5" />
            </md-icon-button>
            <span className="font-mono-key w-6 text-center font-bold tabular-nums">
              {transpose > 0 ? `+${transpose}` : transpose}
            </span>
            <md-icon-button
              onClick={() => onChangeTranspose(Math.min(12, transpose + 1))}
              title={t.pitchIncrease}
            >
              <Plus className="w-3.5 h-3.5" />
            </md-icon-button>
          </div>

          <div className="flex items-center gap-1">
            <Volume2 className="w-4 h-4 opacity-70" />
            <md-slider
              min={0}
              max={100}
              value={Math.round(volume * 100)}
              className="w-28"
              onPointerUp={(e: React.PointerEvent<HTMLElement>) => {
                e.currentTarget.blur();
              }}
              onInput={(e: React.FormEvent<HTMLElement>) => {
                const v = Number((e.currentTarget as HTMLInputElement).value);
                if (!Number.isNaN(v)) onChangeVolume(v / 100);
              }}
              onChange={(e: React.FormEvent<HTMLElement>) => {
                const v = Number((e.currentTarget as HTMLInputElement).value);
                if (!Number.isNaN(v)) onChangeVolume(v / 100);
              }}
            />
          </div>
        </div>
      </div>

      <div
        className="flex items-center justify-between gap-3 pt-2 border-t min-h-[34px] overflow-hidden"
        style={{ borderColor: 'var(--md-surface-high)' }}
      >
        <div className="flex items-center gap-2 shrink-0">
          <motion.span
            key={currentMeasure}
            initial={{ scale: 0.94, opacity: 0.7 }}
            animate={{ scale: 1, opacity: 1 }}
            transition={{ duration: 0.14 }}
            className="font-mono-key text-xs font-bold px-3 py-1 rounded-full tabular-nums min-w-[60px] text-center"
            style={{
              background: 'var(--md-surface-low)',
              color: 'var(--md-on-surface)',
            }}
          >
            {t.measurePrefix} {currentMeasure}
          </motion.span>
          <motion.span
            key={currentChords.join('|') || 'none'}
            initial={{ opacity: 0.6, y: 2 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.14 }}
            className="font-mono-key text-xs font-bold px-3 py-1 rounded-full min-w-[90px] text-center"
            style={{
              background: currentChords.length > 0 ? 'var(--md-chord-bg)' : 'var(--md-surface-low)',
              color: currentChords.length > 0 ? 'var(--md-chord-fg)' : 'var(--md-outline)',
            }}
          >
            {currentChords.length > 0 ? currentChords.join(' → ') : '—'}
          </motion.span>
        </div>

        <div className="flex items-center gap-1.5 text-xs flex-1 min-w-0 overflow-hidden">
          <span className="opacity-60 shrink-0">{t.nextCue}</span>
          {upcomingCue.map((k, i) => (
            <span
              key={i}
              className="font-mono-key text-[11px] font-semibold px-2.5 py-0.5 rounded-md shrink-0"
              style={{
                background: i === 0 ? 'var(--md-primary-container)' : 'var(--md-surface-low)',
                color: i === 0 ? 'var(--md-on-primary-container)' : 'var(--md-on-surface-variant)',
              }}
            >
              {k}
            </span>
          ))}
        </div>
      </div>
    </footer>
  );
};
