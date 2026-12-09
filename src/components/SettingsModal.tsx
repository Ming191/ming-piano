import React, { useEffect } from 'react';
import { AnimatePresence, motion } from 'framer-motion';
import { X } from 'lucide-react';
import type { I18nStrings, Locale } from '../i18n';
import type { LayoutMode, PlayMode } from '../types';

interface SettingsModalProps {
  open: boolean;
  onClose: () => void;
  locale: Locale;
  onChangeLocale: (locale: Locale) => void;
  layout: LayoutMode;
  onChangeLayout: (layout: LayoutMode) => void;
  mode: PlayMode;
  onChangeMode: (mode: PlayMode) => void;
  showNoteNames: boolean;
  onToggleNoteNames: () => void;
  alwaysSustain: boolean;
  onToggleSustain: () => void;
  showWaterfall: boolean;
  onToggleWaterfall: () => void;
  showLyrics: boolean;
  onToggleLyrics: () => void;
  showDebug: boolean;
  onToggleDebug: () => void;
  soundfontPath: string | null;
  onLoadSoundfont: (path: string | null) => Promise<void>;
  t: I18nStrings;
}

export const SettingsModal: React.FC<SettingsModalProps> = ({
  open,
  onClose,
  locale,
  onChangeLocale,
  layout,
  onChangeLayout,
  mode,
  onChangeMode,
  showNoteNames,
  onToggleNoteNames,
  alwaysSustain,
  onToggleSustain,
  showWaterfall,
  onToggleWaterfall,
  showLyrics,
  onToggleLyrics,
  showDebug,
  onToggleDebug,
  soundfontPath,
  onLoadSoundfont,
  t,
}) => {
  const [sf2Input, setSf2Input] = React.useState(soundfontPath ?? '');
  const [sf2Error, setSf2Error] = React.useState<string | null>(null);

  useEffect(() => {
    setSf2Input(soundfontPath ?? '');
    setSf2Error(null);
  }, [soundfontPath, open]);
  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [open, onClose]);

  return (
    <AnimatePresence>
      {open && (
        <motion.div
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.15 }}
          onClick={onClose}
          className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/40 backdrop-blur-[2px]"
        >
          <motion.div
            initial={{ opacity: 0, scale: 0.96, y: 8 }}
            animate={{ opacity: 1, scale: 1, y: 0 }}
            exit={{ opacity: 0, scale: 0.96, y: 8 }}
            transition={{ duration: 0.18, ease: [0.2, 0, 0, 1] }}
            onClick={(e) => e.stopPropagation()}
            className="w-full max-w-[420px] rounded-[28px] p-6 border shadow-2xl flex flex-col gap-5"
            style={{
              background: 'var(--md-surface-low)',
              color: 'var(--md-on-surface)',
              borderColor: 'var(--md-outline-variant)',
            }}
          >
            <div className="flex items-center justify-between">
              <h2 className="text-lg font-bold tracking-tight">{t.settingsTitle}</h2>
              <md-icon-button onClick={onClose} title={t.close}>
                <X className="w-4 h-4" />
              </md-icon-button>
            </div>

            <div className="flex flex-col gap-4 text-sm">
              <div className="flex items-center justify-between gap-4">
                <span className="font-medium">{t.language}</span>
                <md-chip-set>
                  <md-filter-chip
                    label="Tiếng Việt"
                    selected={locale === 'vi' || undefined}
                    onClick={() => onChangeLocale('vi')}
                  />
                  <md-filter-chip
                    label="English"
                    selected={locale === 'en' || undefined}
                    onClick={() => onChangeLocale('en')}
                  />
                </md-chip-set>
              </div>

              <div className="flex items-center justify-between gap-4">
                <span className="font-medium">{t.keyboardLayout}</span>
                <md-chip-set>
                  <md-filter-chip
                    label="TKL 87"
                    selected={layout === 'tkl' || undefined}
                    onClick={() => onChangeLayout('tkl')}
                  />
                  <md-filter-chip
                    label="Full 104"
                    selected={layout === 'full' || undefined}
                    onClick={() => onChangeLayout('full')}
                  />
                </md-chip-set>
              </div>

              <div className="flex items-center justify-between gap-4">
                <span className="font-medium">{t.noteMode}</span>
                <md-chip-set>
                  <md-filter-chip
                    label={t.twoHands}
                    selected={mode === 'full' || undefined}
                    onClick={() => onChangeMode('full')}
                  />
                  <md-filter-chip
                    label={t.accomp}
                    selected={mode === 'accomp' || undefined}
                    onClick={() => onChangeMode('accomp')}
                  />
                </md-chip-set>
              </div>

              <div className="h-px" style={{ background: 'var(--md-outline-variant)', opacity: 0.5 }} />

              <label className="flex items-center justify-between gap-4 cursor-pointer">
                <span>{t.showNoteNames}</span>
                <md-switch selected={showNoteNames || undefined} onClick={onToggleNoteNames} />
              </label>

              <label className="flex items-center justify-between gap-4 cursor-pointer">
                <span>{t.alwaysSustain}</span>
                <md-switch selected={alwaysSustain || undefined} onClick={onToggleSustain} />
              </label>

              <label className="flex items-center justify-between gap-4 cursor-pointer">
                <span>{t.waterfallEffect}</span>
                <md-switch selected={showWaterfall || undefined} onClick={onToggleWaterfall} />
              </label>

              <label className="flex items-center justify-between gap-4 cursor-pointer">
                <span>{t.lyrics}</span>
                <md-switch selected={showLyrics || undefined} onClick={onToggleLyrics} />
              </label>

              <label className="flex items-center justify-between gap-4 cursor-pointer">
                <span>{t.debugLog}</span>
                <md-switch selected={showDebug || undefined} onClick={onToggleDebug} />
              </label>

              <div className="h-px" style={{ background: 'var(--md-outline-variant)', opacity: 0.5 }} />

              <div className="flex flex-col gap-2">
                <div className="flex items-center justify-between">
                  <span className="font-medium">{t.soundfont}</span>
                  {soundfontPath && (
                    <button
                      type="button"
                      onClick={() => void onLoadSoundfont(null)}
                      className="text-xs font-semibold opacity-75 hover:opacity-100 cursor-pointer"
                    >
                      {t.useBuiltin}
                    </button>
                  )}
                </div>
                <div className="flex items-center gap-2">
                  <input
                    type="text"
                    value={sf2Input}
                    onChange={(e) => setSf2Input(e.target.value)}
                    placeholder={t.sf2Placeholder}
                    className="flex-1 min-w-0 px-3 py-1.5 rounded-xl border text-xs bg-transparent"
                    style={{ borderColor: 'var(--md-outline-variant)' }}
                  />
                  <button
                    type="button"
                    onClick={() => {
                      const trimmed = sf2Input.trim();
                      setSf2Error(null);
                      void onLoadSoundfont(trimmed || null).catch((err: unknown) => {
                        setSf2Error(err instanceof Error ? err.message : String(err));
                      });
                    }}
                    className="px-3 py-1.5 rounded-xl text-xs font-semibold border cursor-pointer shrink-0"
                    style={{
                      background: 'var(--md-surface)',
                      borderColor: 'var(--md-outline-variant)',
                    }}
                  >
                    {t.load}
                  </button>
                </div>
                {sf2Error && <span className="text-[11px] text-red-500">{sf2Error}</span>}
              </div>
            </div>

            <div className="flex justify-end pt-1">
              <md-filled-button onClick={onClose} style={{ minWidth: '92px' }}>
                {t.done}
              </md-filled-button>
            </div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
};
