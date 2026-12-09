import React, { useEffect } from 'react';
import { AnimatePresence, motion } from 'framer-motion';
import { X } from 'lucide-react';
import type { LayoutMode, PlayMode } from '../types';

interface SettingsModalProps {
  open: boolean;
  onClose: () => void;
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
}

export const SettingsModal: React.FC<SettingsModalProps> = ({
  open,
  onClose,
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
}) => {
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
              <h2 className="text-lg font-bold tracking-tight">Cài đặt</h2>
              <md-icon-button onClick={onClose} title="Đóng">
                <X className="w-4 h-4" />
              </md-icon-button>
            </div>

            <div className="flex flex-col gap-4 text-sm">
              <div className="flex items-center justify-between gap-4">
                <span className="font-medium">Layout bàn phím</span>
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
                <span className="font-medium">Chế độ nốt</span>
                <md-chip-set>
                  <md-filter-chip
                    label="2 Tay"
                    selected={mode === 'full' || undefined}
                    onClick={() => onChangeMode('full')}
                  />
                  <md-filter-chip
                    label="Đệm"
                    selected={mode === 'accomp' || undefined}
                    onClick={() => onChangeMode('accomp')}
                  />
                </md-chip-set>
              </div>

              <div className="h-px" style={{ background: 'var(--md-outline-variant)', opacity: 0.5 }} />

              <label className="flex items-center justify-between gap-4 cursor-pointer">
                <span>Hiển thị tên nốt</span>
                <md-switch selected={showNoteNames || undefined} onClick={onToggleNoteNames} />
              </label>

              <label className="flex items-center justify-between gap-4 cursor-pointer">
                <span>Giữ ngân (Sustain)</span>
                <md-switch selected={alwaysSustain || undefined} onClick={onToggleSustain} />
              </label>

              <label className="flex items-center justify-between gap-4 cursor-pointer">
                <span>Hiệu ứng Waterfall</span>
                <md-switch selected={showWaterfall || undefined} onClick={onToggleWaterfall} />
              </label>

              <label className="flex items-center justify-between gap-4 cursor-pointer">
                <span>Lời bài hát</span>
                <md-switch selected={showLyrics || undefined} onClick={onToggleLyrics} />
              </label>

              <label className="flex items-center justify-between gap-4 cursor-pointer">
                <span>Audio & Input Debug Log</span>
                <md-switch selected={showDebug || undefined} onClick={onToggleDebug} />
              </label>
            </div>

            <div className="flex justify-end pt-1">
              <md-filled-button onClick={onClose} style={{ minWidth: '92px' }}>
                Xong
              </md-filled-button>
            </div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
};
