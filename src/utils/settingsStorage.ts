import type { LayoutMode, PlayMode } from '../types';

const STORAGE_KEY = 'eop_studio_settings_v1';

export interface PersistedSettings {
  dark: boolean;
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
}

export const DEFAULT_SETTINGS: PersistedSettings = {
  dark: false,
  selectedSlug: 'camonnguoidathuccungtoi',
  layout: 'tkl',
  mode: 'full',
  showNoteNames: true,
  alwaysSustain: true,
  showWaterfall: true,
  showLyrics: false,
  showGuide: true,
  volume: 100,
  speed: 1.0,
  transpose: 0,
  selectedMidiId: 'web',
};

export function loadSettings(): PersistedSettings {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return DEFAULT_SETTINGS;
    const parsed = JSON.parse(raw) as Partial<PersistedSettings>;
    return {
      ...DEFAULT_SETTINGS,
      ...parsed,
    };
  } catch {
    return DEFAULT_SETTINGS;
  }
}

export function saveSettings(settings: PersistedSettings): void {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
  } catch {
    // ignore quota/private mode errors
  }
}
