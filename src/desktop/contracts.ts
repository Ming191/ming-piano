export type LayoutMode = 'tkl' | 'full';
export type PlayMode = 'full' | 'accomp';
export type LabelMode = 'keys' | 'notes' | 'both';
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
  midi: number;
  noteName: string;
  hand: HandRole;
}

export interface ScoreNote {
  tOn: number;
  tOff: number;
  tiedFromPrevious?: boolean;
  midi: number;
  noteName: string;
  hand: 0 | 1;
  vel: number;
  scancode: number;
  webCode: string;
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
  labelMode: LabelMode;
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

export type SettingsPatch = Partial<Omit<AppSettings,
  'selectedSlug' | 'layout' | 'mode' | 'selectedMidiId' | 'soundfontPath'>>;

export type ErrorCode = 'NoSong' | 'AudioUnavailable' | 'DeviceUnavailable' | 'InvalidScore'
  | 'Storage' | 'Superseded' | 'Internal';

export interface CommandError {
  code: ErrorCode;
  message: string;
}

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
  keyTrace?: { id: number; code: string; down: boolean; sentMs: number };
  isPlaying: boolean;
  currentMs: number;
  totalDurationMs: number;
  currentMeasure: number;
  sustain: boolean;
  audioBackend: string;
  selectedMidiId: string;
  soundfontPath: string | null;
  soundfontName: string | null;
  pianissimoAvailable: boolean;
  autoCodes: string[];
  autoMidis: AutoMidiNote[];
  userCodes: string[];
  userMidis: number[];
}

export interface SongSelectionPayload {
  seq: number;
  song: SongData;
}

export interface ImportSongResponse {
  seq: number;
  catalog: SongCatalogItem[];
  selected: boolean;
  song: SongData | null;
  slug: string | null;
}

export interface LogEventPayload {
  level: 'input' | 'audio' | 'warn' | 'info' | 'error';
  event: string;
  detail: string;
}

export interface BootstrapPayload {
  settings: AppSettings;
  catalog: SongCatalogItem[];
  song: SongData | null;
  midiOutputs: MidiOutputInfo[];
  snapshot: EngineSnapshot;
  migrationError: string | null;
  audioError?: boolean;
}
