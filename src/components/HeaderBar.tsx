import React from 'react';
import { FileUp, Moon, Music2, PanelRight, Settings, Sun } from 'lucide-react';
import { M3SelectMenu } from './M3SelectMenu';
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
  showGuide: boolean;
  onToggleGuide: () => void;
  onOpenSettings: () => void;
  dark: boolean;
  onToggleDark: () => void;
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
  showGuide,
  onToggleGuide,
  onOpenSettings,
  dark,
  onToggleDark,
}) => {
  const nativeLabel =
    audioBackend === 'rustysynth' && soundfontName
      ? `SoundFont: ${soundfontName}`
      : 'Rust Synth (Built-in)';

  const audioOptions = [
    {
      value: 'native',
      label: nativeLabel,
    },
    ...(pianissimoAvailable
      ? [{ value: 'pianissimo', label: 'Pianissimo VST (Bridge)' }]
      : []),
    ...midiOutputs.map((o) => ({
      value: o.id,
      label: `MIDI: ${o.name}`,
    })),
    { value: '__refresh__', label: '↻ Quét cổng MIDI' },
  ];

  return (
    <header
      className="shrink-0 px-5 py-2.5 border-b flex flex-wrap items-center justify-between gap-3"
      style={{
        background: 'var(--md-surface-low)',
        borderColor: 'var(--md-outline-variant)',
      }}
    >
      <div className="flex items-center gap-3">
        <div
          className="w-9 h-9 rounded-2xl flex items-center justify-center shadow-xs"
          style={{ background: 'var(--md-primary)', color: 'var(--md-on-primary)' }}
        >
          <Music2 className="w-5 h-5" />
        </div>
        <h1 className="text-lg font-bold tracking-tight">Ming Piano</h1>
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
          title="Import MusicXML / MIDI / EOP"
        >
          <FileUp className="w-4 h-4" />
        </md-filled-tonal-icon-button>

        <md-icon-button
          onClick={onToggleGuide}
          title={showGuide ? 'Ẩn bảng Ô nhịp' : 'Hiện bảng Ô nhịp'}
          style={showGuide ? { color: 'var(--md-primary)' } : undefined}
        >
          <PanelRight className="w-4 h-4" />
        </md-icon-button>

        <md-filled-tonal-icon-button onClick={onOpenSettings} title="Cài đặt">
          <Settings className="w-4 h-4" />
        </md-filled-tonal-icon-button>

        <md-icon-button onClick={onToggleDark} title="Đổi giao diện Sáng / Tối">
          {dark ? <Sun className="w-4 h-4" /> : <Moon className="w-4 h-4" />}
        </md-icon-button>
      </div>
    </header>
  );
};
