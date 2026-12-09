import React, { useEffect, useState } from 'react';
import { motion } from 'framer-motion';
import { getCurrentWindow } from '@tauri-apps/api/window';
import {
  Copy,
  FileUp,
  Minus,
  Moon,
  Music2,
  PanelRight,
  Settings,
  Square,
  Sun,
  Trash2,
  X,
} from 'lucide-react';
import { M3SelectMenu } from './M3SelectMenu';
import type { I18nStrings } from '../i18n';
import type { MidiOutputInfo, SongCatalogItem } from '../types';

interface HeaderBarProps {
  audioBackend: string;
  soundfontName: string | null;
  pianissimoAvailable: boolean;
  midiOutputs: MidiOutputInfo[];
  selectedMidiId: string;
  onSelectMidiOutput: (id: string) => void;
  catalog: SongCatalogItem[];
  selectedSlug: string;
  onSelectSlug: (slug: string) => void;
  onImportSong: () => void;
  onDeleteSong: (slug: string) => void;
  showGuide: boolean;
  onToggleGuide: () => void;
  onOpenSettings: () => void;
  dark: boolean;
  onToggleDark: () => void;
  t: I18nStrings;
}

export const HeaderBar: React.FC<HeaderBarProps> = ({
  audioBackend,
  soundfontName,
  pianissimoAvailable,
  midiOutputs,
  selectedMidiId,
  onSelectMidiOutput,
  catalog,
  selectedSlug,
  onSelectSlug,
  onImportSong,
  onDeleteSong,
  showGuide,
  onToggleGuide,
  onOpenSettings,
  dark,
  onToggleDark,
  t,
}) => {
  const [isMaximized, setIsMaximized] = useState(false);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    try {
      const win = getCurrentWindow();
      void win.isMaximized().then(setIsMaximized).catch(() => {});
      void win
        .onResized(() => {
          void win.isMaximized().then(setIsMaximized).catch(() => {});
        })
        .then((fn) => {
          unlisten = fn;
        })
        .catch(() => {});
    } catch {
      // Ignore outside Tauri
    }
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  const handleMinimize = () => {
    try {
      void getCurrentWindow().minimize();
    } catch {
      // ignore
    }
  };

  const handleToggleMaximize = () => {
    try {
      void getCurrentWindow().toggleMaximize();
    } catch {
      // ignore
    }
  };

  const handleClose = () => {
    try {
      void getCurrentWindow().close();
    } catch {
      // ignore
    }
  };

  const selectedSongItem = catalog.find((c) => c.slug === selectedSlug);
  const canDeleteSelected = Boolean(selectedSongItem?.isCustom);

  const nativeLabel =
    audioBackend === 'rustysynth' && soundfontName
      ? `SoundFont: ${soundfontName}`
      : t.rustSynthBuiltin;

  const audioOptions = [
    {
      value: 'native',
      label: nativeLabel,
    },
    ...(pianissimoAvailable
      ? [{ value: 'pianissimo', label: t.pianissimoBridge }]
      : []),
    ...midiOutputs.map((o) => ({
      value: o.id,
      label: `MIDI: ${o.name}`,
    })),
    { value: '__refresh__', label: t.refreshMidi },
  ];

  return (
    <header
      data-tauri-drag-region
      onDoubleClick={(e) => {
        if (e.target === e.currentTarget) {
          handleToggleMaximize();
        }
      }}
      className="shrink-0 px-4 py-2 border-b flex items-center justify-between gap-3"
      style={{
        background: 'var(--md-surface-low)',
        borderColor: 'var(--md-outline-variant)',
      }}
    >
      <div
        data-tauri-drag-region
        onDoubleClick={handleToggleMaximize}
        className="flex items-center gap-2.5 pr-4 select-none"
      >
        <div
          data-tauri-drag-region
          className="w-8 h-8 rounded-xl flex items-center justify-center shadow-xs pointer-events-none"
          style={{ background: 'var(--md-primary)', color: 'var(--md-on-primary)' }}
        >
          <Music2 className="w-4 h-4" />
        </div>
        <h1
          data-tauri-drag-region
          className="text-base font-bold tracking-tight pointer-events-none"
        >
          {t.appName}
        </h1>
      </div>

      <div className="flex flex-wrap items-center gap-2">
        <M3SelectMenu
          value={selectedMidiId}
          options={audioOptions}
          onChange={onSelectMidiOutput}
        />

        <M3SelectMenu
          value={selectedSlug}
          options={catalog.map((c) => ({ value: c.slug, label: c.title }))}
          onChange={onSelectSlug}
        />

        <md-filled-tonal-icon-button
          onClick={onImportSong}
          title={t.importScore}
        >
          <FileUp className="w-4 h-4" />
        </md-filled-tonal-icon-button>

        {canDeleteSelected && (
          <md-icon-button
            onClick={() => onDeleteSong(selectedSlug)}
            title={t.deleteImported}
            style={{ color: '#e5484d' }}
          >
            <Trash2 className="w-4 h-4" />
          </md-icon-button>
        )}

        <md-icon-button
          onClick={onToggleGuide}
          title={showGuide ? t.hideGuide : t.showGuide}
          style={showGuide ? { color: 'var(--md-primary)' } : undefined}
        >
          <PanelRight className="w-4 h-4" />
        </md-icon-button>

        <md-filled-tonal-icon-button onClick={onOpenSettings} title={t.settings}>
          <Settings className="w-4 h-4" />
        </md-filled-tonal-icon-button>

        <md-icon-button onClick={onToggleDark} title={t.toggleTheme}>
          {dark ? <Sun className="w-4 h-4" /> : <Moon className="w-4 h-4" />}
        </md-icon-button>

        {/* Chromebook / Material 3 Window Controls */}
        <div
          className="flex items-center gap-1 pl-2 ml-1 border-l"
          style={{ borderColor: 'var(--md-outline-variant)' }}
        >
          <motion.button
            type="button"
            whileHover={{ scale: 1.08 }}
            whileTap={{ scale: 0.92 }}
            transition={{ duration: 0.12 }}
            onClick={handleMinimize}
            title={t.minimize}
            className="w-7 h-7 rounded-full flex items-center justify-center transition-colors hover:bg-black/10 dark:hover:bg-white/15 cursor-pointer"
          >
            <Minus className="w-3.5 h-3.5 opacity-80" />
          </motion.button>
          <motion.button
            type="button"
            whileHover={{ scale: 1.08 }}
            whileTap={{ scale: 0.92 }}
            transition={{ duration: 0.12 }}
            onClick={handleToggleMaximize}
            title={isMaximized ? t.restore : t.maximize}
            className="w-7 h-7 rounded-full flex items-center justify-center transition-colors hover:bg-black/10 dark:hover:bg-white/15 cursor-pointer"
          >
            {isMaximized ? (
              <Copy className="w-3 h-3 opacity-80" />
            ) : (
              <Square className="w-3 h-3 opacity-80" />
            )}
          </motion.button>
          <motion.button
            type="button"
            whileHover={{ scale: 1.08 }}
            whileTap={{ scale: 0.92 }}
            transition={{ duration: 0.12 }}
            onClick={handleClose}
            title={t.close}
            className="w-7 h-7 rounded-full flex items-center justify-center transition-colors hover:bg-red-500/20 dark:hover:bg-red-500/25 hover:text-red-500 cursor-pointer"
          >
            <X className="w-3.5 h-3.5 opacity-85" />
          </motion.button>
        </div>
      </div>
    </header>
  );
};
