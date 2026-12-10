export type LayoutMode = 'tkl' | 'full';
export type PlayMode = 'full' | 'accomp';
export type HandRole = 'rh' | 'lh' | 'both' | 'unused';

export interface SongVariant {
  layout: LayoutMode;
  mode: PlayMode;
  file: string;
  noteCount: number;
}

export interface SongCatalogItem {
  slug: string;
  title: string;
  isCustom?: boolean;
  variants: SongVariant[];
}

export interface KeymapEntry {
  scancode: number;
  keyLabel: string;
  midi: number;
  noteName: string;
  hand: HandRole;
}

export interface ScoreNote {
  tOn: number;
  tOff: number;
  midi: number;
  noteName: string;
  hand: 0 | 1;
  vel: number;
  scancode: number;
  webCode: string;
  keyLabel: string;
  measure: number;
  lyric: string;
}

export interface SongData {
  id: string;
  title: string;
  bpm: number;
  timeSig: [number, number];
  layout: LayoutMode;
  mode: PlayMode;
  measureChords: Record<string, string[]>;
  measureLyrics: Record<string, string>;
  keymap: Record<string, KeymapEntry>;
  notes: ScoreNote[];
}

export interface AppSettings {
  dark: boolean;
  locale: 'vi' | 'en';
  selectedSlug: string;
  layout: LayoutMode;
  mode: PlayMode;
  showNoteNames: boolean;
  alwaysSustain: boolean;
  showWaterfall: boolean;
  showLyrics: boolean;
  showGuide: boolean;
  volume: number;
  speed: number;
  transpose: number;
  selectedMidiId: string;
  soundfontPath: string | null;
}

export type SettingsPatch = Partial<AppSettings>;

export interface MidiOutputInfo {
  id: string;
  name: string;
}

export interface AutoMidiNote {
  midi: number;
  hand: 0 | 1;
}

export interface EngineSnapshot {
  seq: number;
  isPlaying: boolean;
  currentMs: number;
  totalDurationMs: number;
  currentMeasure: number;
  sustain: boolean;
  audioBackend: string;
  soundfontName: string | null;
  pianissimoAvailable: boolean;
  autoCodes: string[];
  autoMidis: AutoMidiNote[];
  userCodes: string[];
  userMidis: number[];
}

export interface SongSelectionPayload {
  song: SongData;
  customLyrics: Record<string, string>;
}

export interface ImportSongResponse {
  catalog: SongCatalogItem[];
  song: SongData;
  customLyrics: Record<string, string>;
  slug: string;
}

export interface LogEventPayload {
  level: 'input' | 'audio' | 'warn' | 'info';
  event: string;
  detail: string;
}

export interface BootstrapPayload {
  settings: AppSettings;
  catalog: SongCatalogItem[];
  song: SongData | null;
  customLyrics: Record<string, string>;
  midiOutputs: MidiOutputInfo[];
  snapshot: EngineSnapshot;
  migrationError: string | null;
}
