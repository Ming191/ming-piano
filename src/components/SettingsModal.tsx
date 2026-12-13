import React, { useEffect, useLayoutEffect, useRef } from 'react';
import { AnimatePresence, motion } from 'framer-motion';
import { X } from 'lucide-react';
import type { I18nStrings, Locale } from '../i18n';
import type { LabelMode, LayoutMode, PlayMode } from '../desktop/contracts';

interface SettingsModalProps {
  open: boolean;
  onClose: () => void;
  locale: Locale;
  onChangeLocale: (locale: Locale) => void;
  hasSong: boolean;
  layout: LayoutMode;
  onChangeLayout: (layout: LayoutMode) => void;
  mode: PlayMode;
  onChangeMode: (mode: PlayMode) => void;
  labelMode: LabelMode;
  onChangeLabelMode: (mode: LabelMode) => void;
  alwaysSustain: boolean;
  onToggleSustain: () => void;
  showWaterfall: boolean;
  onToggleWaterfall: () => void;
  showLyrics: boolean;
  onToggleLyrics: () => void;
  showDebug: boolean;
  onToggleDebug: () => void;
  soundfontPath: string | null;
  onLoadSoundfont: (chooseFile: boolean) => void;
  t: I18nStrings;
}

export const SettingsModal: React.FC<SettingsModalProps> = ({
  open,
  onClose,
  locale,
  onChangeLocale,
  hasSong,
  layout,
  onChangeLayout,
  mode,
  onChangeMode,
  labelMode,
  onChangeLabelMode,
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
  const labelGroup = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    if (open) labelGroup.current?.querySelector<HTMLElement>('[aria-pressed="true"]')?.focus();
  }, [open]);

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
            role="dialog"
            aria-modal="true"
            aria-label={t.settingsTitle}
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
                    disabled={!hasSong}
                    selected={layout === 'tkl' || undefined}
                    onClick={() => onChangeLayout('tkl')}
                  />
                  <md-filter-chip
                    label="Full 104"
                    disabled={!hasSong}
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
                    disabled={!hasSong}
                    selected={mode === 'full' || undefined}
                    onClick={() => onChangeMode('full')}
                  />
                  <md-filter-chip
                    label={t.accomp}
                    disabled={!hasSong}
                    selected={mode === 'accomp' || undefined}
                    onClick={() => onChangeMode('accomp')}
                  />
                </md-chip-set>
              </div>

              <div className="h-px" style={{ background: 'var(--md-outline-variant)', opacity: 0.5 }} />

              <div className="flex flex-wrap items-center justify-between gap-2">
                <span>{t.noteLabels}</span>
                <div ref={labelGroup} role="group" aria-label={t.noteLabels} className="inline-flex rounded-full border border-(--md-outline-variant)">
                  {([['keys', t.labelKeys], ['notes', t.labelNotes], ['both', t.labelBoth]] as const).map(([value, label]) => (
                    <button
                      key={value}
                      type="button"
                      aria-pressed={labelMode === value}
                      onClick={() => onChangeLabelMode(value)}
                      className="relative cursor-pointer px-3 py-2 text-xs font-semibold whitespace-nowrap not-first:border-l border-(--md-outline-variant) first:rounded-l-full last:rounded-r-full hover:bg-(--md-surface-container) aria-pressed:bg-(--md-primary-container) aria-pressed:text-(--md-on-primary-container) focus-visible:z-10 focus-visible:outline-2 focus-visible:outline-(--md-primary)"
                    >
                      {label}
                    </button>
                  ))}
                </div>
              </div>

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
                      onClick={() => void onLoadSoundfont(false)}
                      className="text-xs font-semibold opacity-75 hover:opacity-100 cursor-pointer"
                    >
                      {t.useBuiltin}
                    </button>
                  )}
                </div>
                <div className="flex items-center gap-2">
                  {soundfontPath && <span className="min-w-0 flex-1 truncate text-xs">{soundfontPath.split(/[\\/]/).pop()}</span>}
                  <button
                    type="button"
                    onClick={() => void onLoadSoundfont(true)}
                    className="px-3 py-1.5 rounded-xl text-xs font-semibold border cursor-pointer shrink-0"
                    style={{
                      background: 'var(--md-surface)',
                      borderColor: 'var(--md-outline-variant)',
                    }}
                  >
                    {t.chooseSoundfont}
                  </button>
                </div>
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
