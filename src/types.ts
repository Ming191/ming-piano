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
