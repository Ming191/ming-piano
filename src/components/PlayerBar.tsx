import React from 'react';
import { motion } from 'framer-motion';
import { Minus, Pause, Play, Plus, Volume2 } from 'lucide-react';
import type { MdSlider } from '@material/web/slider/slider.js';
import { M3SelectMenu } from './M3SelectMenu';
import type { I18nStrings } from '../i18n';

function formatTime(ms: number): string {
  const totalSec = Math.max(0, Math.floor(ms / 1000));
  const m = Math.floor(totalSec / 60);
  const s = totalSec % 60;
  return `${m}:${s.toString().padStart(2, '0')}`;
}

function useSliderDraft(value: number, commit: (value: number) => Promise<void>) {
  const [preview, setPreview] = React.useState<number | null>(null);
  const [pending, setPending] = React.useState<{ value: number } | null>(null);
  const interaction = React.useRef(0);
  const shown = preview ?? pending?.value ?? value;

  return {
    value: shown,
    onPointerDown: () => {
      interaction.current++;
      setPreview(shown);
    },
    onPointerCancel: async (e: React.PointerEvent<HTMLElement>) => {
      const id = ++interaction.current;
      // Let the Material slider apply its last input before restoring the saved value.
      await (e.currentTarget as MdSlider).updateComplete;
      if (interaction.current === id) setPreview(null);
    },
    onPointerUp: (e: React.PointerEvent<HTMLElement>) => {
      e.currentTarget.blur();
      const id = interaction.current;
      // A release at the starting value may not emit change.
      requestAnimationFrame(() => {
        if (interaction.current === id) setPreview(null);
      });
    },
    onInput: (e: React.FormEvent<HTMLElement>) => {
      const next = (e.currentTarget as MdSlider).value;
      if (next !== undefined && Number.isFinite(next)) setPreview(next);
    },
    onChange: async (e: React.FormEvent<HTMLElement>) => {
      const next = (e.currentTarget as MdSlider).value;
      if (next === undefined || !Number.isFinite(next)) return;
      interaction.current++;
      const saved = { value: next };
      setPending(saved);
      setPreview(null);
      try {
        await commit(next);
      } finally {
        setPending(current => current === saved ? null : current);
      }
    },
  };
}

interface PlayerBarProps {
  canPlay: boolean;
  isPlaying: boolean;
  onTogglePlay: () => void;
  currentMs: number;
  totalDurationMs: number;
  onSeek: (ms: number) => Promise<void>;
  speed: number;
  onChangeSpeed: (speed: number) => void;
  transpose: number;
  onChangeTranspose: (next: number) => void;
  volume: number;
  onChangeVolume: (vol: number) => Promise<void>;
  currentMeasure: number;
  currentChords: string[];
  upcomingCue: string[];
  t: I18nStrings;
}

export const PlayerBar: React.FC<PlayerBarProps> = ({
  isPlaying,
  onTogglePlay,
  canPlay,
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
  const durationMs = Math.round(totalDurationMs);
  const seekSlider = useSliderDraft(Math.min(Math.round(currentMs), durationMs), onSeek);
  const volumeSlider = useSliderDraft(Math.round(volume * 100), value => onChangeVolume(value / 100));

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
            disabled={!canPlay}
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
            {formatTime(Math.min(seekSlider.value, durationMs))}
          </span>
          <md-slider
            min={0}
            max={Math.max(1, durationMs)}
            disabled={durationMs <= 0}
            {...seekSlider}
            value={Math.min(seekSlider.value, durationMs)}
            className="flex-1"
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
              {...volumeSlider}
              className="w-28"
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
