import { getCurrentWindow } from '@tauri-apps/api/window';
import { invoke, isTauri } from '@tauri-apps/api/core';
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
} from './contracts';

export const pianoClient = {
  usesRawKeyboard: () => isTauri() && navigator.userAgent.includes('Windows'),
  window: () => isTauri() ? getCurrentWindow() : null,

  getBootstrap: (): Promise<BootstrapPayload> => invoke('get_bootstrap'),

  selectSong: (slug: string, layout: LayoutMode, mode: PlayMode): Promise<SongSelectionPayload> =>
    invoke('select_song', { slug, layout, mode }),

  importSongDialog: (): Promise<ImportSongResponse | null> => invoke('import_song_dialog'),

  deleteSong: (slug: string): Promise<ImportSongResponse> => invoke('delete_song', { slug }),

  updateSettings: (patch: SettingsPatch): Promise<AppSettings> =>
    invoke('update_settings', { patch }),

  listMidiOutputs: (): Promise<MidiOutputInfo[]> => invoke('list_midi_outputs'),

  selectMidiOutput: (id: string): Promise<EngineSnapshot> =>
    invoke('select_midi_output', { id }),

  loadSoundfont: (chooseFile: boolean): Promise<[EngineSnapshot, string | null] | null> =>
    invoke('load_soundfont', { chooseFile }),

  playToggle: (): Promise<EngineSnapshot> => invoke('play_toggle'),

  stopPlayback: (): Promise<EngineSnapshot> => invoke('stop_playback'),

  seekMs: (ms: number): Promise<EngineSnapshot> => invoke('seek_ms', { ms }),

  setKeyboardSuspended: (suspended: boolean): Promise<void> => invoke('set_keyboard_suspended', { suspended }),

  pcKeyDown: (code: string): Promise<void> => invoke('pc_key_down', { code }),

  pcKeyUp: (code: string): Promise<void> => invoke('pc_key_up', { code }),

  keyUiTrace: (id: number, seq: number, ipcMs: number, status: string, commitMs?: number, nextFrameMs?: number, active?: boolean): Promise<void> =>
    invoke('key_ui_trace', { id, seq, ipcMs, status, commitMs, nextFrameMs, active }),

  pianoNoteOn: (midi: number, pointerId: number): Promise<void> => invoke('piano_note_on', { midi, pointerId }),

  pianoNoteOff: (midi: number, pointerId: number): Promise<void> => invoke('piano_note_off', { midi, pointerId }),

  onState: (cb: (snap: EngineSnapshot) => void): Promise<UnlistenFn> =>
    listen<EngineSnapshot>('engine-state', (e) => cb(e.payload)),

  onLog: (cb: (log: LogEventPayload) => void): Promise<UnlistenFn> =>
    listen<LogEventPayload>('engine-log', (e) => cb(e.payload)),
};

export type PianoClient = typeof pianoClient;
