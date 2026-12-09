import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  AppSettings,
  BootstrapPayload,
  EngineSnapshot,
  ImportSongResponse,
  LayoutMode,
  LogEventPayload,
  MidiOutputInfo,
  PlayMode,
  SettingsPatch,
  SongSelectionPayload,
} from '../types';

export const engineClient = {
  getBootstrap: (): Promise<BootstrapPayload> => invoke('get_bootstrap'),

  selectSong: (slug: string, layout: LayoutMode, mode: PlayMode): Promise<SongSelectionPayload> =>
    invoke('select_song', { slug, layout, mode }),

  saveCustomLyric: (
    slug: string,
    measureNum: number,
    lyric: string,
  ): Promise<Record<string, string>> => invoke('save_custom_lyric', { slug, measureNum, lyric }),

  importSongDialog: (): Promise<ImportSongResponse | null> => invoke('import_song_dialog'),

  deleteSong: (slug: string): Promise<ImportSongResponse> => invoke('delete_song', { slug }),

  updateSettings: (patch: SettingsPatch): Promise<AppSettings> =>
    invoke('update_settings', { patch }),

  listMidiOutputs: (): Promise<MidiOutputInfo[]> => invoke('list_midi_outputs'),

  selectMidiOutput: (id: string): Promise<EngineSnapshot> =>
    invoke('select_midi_output', { id }),

  loadSoundfont: (path: string | null): Promise<EngineSnapshot> =>
    invoke('load_soundfont', { path }),

  playToggle: (): Promise<EngineSnapshot> => invoke('play_toggle'),

  stopPlayback: (): Promise<EngineSnapshot> => invoke('stop_playback'),

  seekMs: (ms: number): Promise<EngineSnapshot> => invoke('seek_ms', { ms }),

  pcKeyDown: (code: string): Promise<void> => invoke('pc_key_down', { code }),

  pcKeyUp: (code: string): Promise<void> => invoke('pc_key_up', { code }),

  pianoNoteOn: (midi: number): Promise<void> => invoke('piano_note_on', { midi }),

  pianoNoteOff: (midi: number): Promise<void> => invoke('piano_note_off', { midi }),

  onState: (cb: (snap: EngineSnapshot) => void): Promise<UnlistenFn> =>
    listen<EngineSnapshot>('engine-state', (e) => cb(e.payload)),

  onLog: (cb: (log: LogEventPayload) => void): Promise<UnlistenFn> =>
    listen<LogEventPayload>('engine-log', (e) => cb(e.payload)),
};
