import React, { useEffect, useState } from 'react';
import { motion } from 'framer-motion';
import { Copy, Trash2, X } from 'lucide-react';
import { debugLog, type DebugLogEntry } from '../utils/debugLog';
import type { I18nStrings } from '../i18n';

interface DebugPanelProps {
  audioBackend: string;
  soundfontName: string | null;
  sustain: boolean;
  t: I18nStrings;
  onClose: () => void;
}

export const DebugPanel: React.FC<DebugPanelProps> = ({
  audioBackend,
  soundfontName,
  sustain,
  t,
  onClose,
}) => {
  const [entries, setEntries] = useState<DebugLogEntry[]>(() => debugLog.getEntries());
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    return debugLog.subscribe(setEntries);
  }, []);

  const handleCopy = async () => {
    const text = entries
      .slice()
      .reverse()
      .map((e) => `[${e.ts}] (+${e.dtMs}ms) [${e.level.toUpperCase()}] ${e.event}: ${e.detail}`)
      .join('\n');
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    } catch {
      // ignore
    }
  };

  return (
    <motion.section
      initial={{ opacity: 0, y: -8, scale: 0.99 }}
      animate={{ opacity: 1, y: 0, scale: 1 }}
      exit={{ opacity: 0, y: -8, scale: 0.99 }}
      transition={{ duration: 0.18, ease: [0.2, 0, 0, 1] }}
      className="rounded-3xl p-4 border flex flex-col gap-2.5"
      style={{
        background: 'var(--md-surface-low)',
        borderColor: 'var(--md-outline-variant)',
      }}
    >
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex flex-wrap items-center gap-2 text-xs">
          <span className="font-bold">Audio & Input Debug Log</span>
          <span
            className="font-mono-key px-2.5 py-0.5 rounded-full font-semibold"
            style={{ background: 'var(--md-surface)', color: 'var(--md-on-surface-variant)' }}
          >
            backend={audioBackend} · sf2={soundfontName ?? 'none'} · sus={sustain ? 'on' : 'off'}
          </span>
        </div>
        <div className="flex items-center gap-1.5">
          <md-outlined-button onClick={handleCopy}>
            <Copy slot="icon" className="w-3.5 h-3.5" />
            {copied ? t.copied : t.copy}
          </md-outlined-button>
          <md-outlined-button onClick={() => debugLog.clear()}>
            <Trash2 slot="icon" className="w-3.5 h-3.5" />
            {t.clear}
          </md-outlined-button>
          <md-icon-button onClick={onClose} title={t.close}>
            <X className="w-4 h-4" />
          </md-icon-button>
        </div>
      </div>

      <div
        className="rounded-2xl p-2.5 border max-h-56 overflow-y-auto font-mono-key text-[11px] leading-relaxed"
        style={{
          background: 'var(--md-surface)',
          borderColor: 'var(--md-outline-variant)',
        }}
      >
        {entries.length === 0 ? (
          <div className="opacity-50 py-2 text-center">
            {t.noLogs}
          </div>
        ) : (
          entries.map((e) => {
            let badgeBg = 'var(--md-surface-high)';
            let badgeColor = 'var(--md-on-surface)';
            if (e.level === 'input') {
              badgeBg = 'var(--md-primary-container)';
              badgeColor = 'var(--md-on-primary-container)';
            } else if (e.level === 'audio') {
              badgeBg = 'var(--md-tertiary-container)';
              badgeColor = 'var(--md-on-tertiary-container)';
            } else if (e.level === 'warn') {
              badgeBg = 'var(--md-secondary-container)';
              badgeColor = 'var(--md-on-secondary-container)';
            }

            return (
              <div key={e.id} className="flex items-baseline gap-2 py-0.5 border-b border-black/5 last:border-0">
                <span className="opacity-50 shrink-0">{e.ts}</span>
                <span
                  className="px-1.5 py-0 rounded text-[10px] font-bold shrink-0"
                  style={{ background: badgeBg, color: badgeColor }}
                >
                  {e.event}
                </span>
                <span className="break-all opacity-90">{e.detail}</span>
              </div>
            );
          })
        )}
      </div>
    </motion.section>
  );
};
