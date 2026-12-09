import React from 'react';
import { Moon, Music2, Settings, Sun } from 'lucide-react';
import { M3SelectMenu } from './M3SelectMenu';
import type { MidiOutputInfo } from '../audio/midiOut';
import type { SongCatalogItem } from '../types';

interface HeaderBarProps {
  audioReady: boolean;
  midiOutputs: MidiOutputInfo[];
  selectedMidiId: string;
  onSelectMidiOutput: (id: string) => void;
  catalog: SongCatalogItem[];
  selectedSlug: string;
  onSelectSlug: (slug: string) => void;
  onOpenSettings: () => void;
  dark: boolean;
  onToggleDark: () => void;
}

export const HeaderBar: React.FC<HeaderBarProps> = ({
  audioReady,
  midiOutputs,
  selectedMidiId,
  onSelectMidiOutput,
  catalog,
  selectedSlug,
  onSelectSlug,
  onOpenSettings,
  dark,
  onToggleDark,
}) => {
  return (
    <header
      className="rounded-3xl px-5 py-3 border flex flex-wrap items-center justify-between gap-3"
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
          options={[
            {
              value: 'web',
              label: audioReady ? 'Steinway (Web)' : 'WebAudio (Đang tải...)',
            },
            ...midiOutputs.map((o) => ({
              value: o.id,
              label: `MIDI: ${o.name}`,
            })),
            { value: '__refresh__', label: '↻ Quét cổng MIDI' },
          ]}
          onChange={onSelectMidiOutput}
        />

        <M3SelectMenu
          value={selectedSlug}
          options={catalog.map((c) => ({ value: c.slug, label: c.title }))}
          onChange={onSelectSlug}
        />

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
