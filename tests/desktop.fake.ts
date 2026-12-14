import { mockIPC, mockWindows } from '@tauri-apps/api/mocks';
import { emit } from '@tauri-apps/api/event';
import type { BootstrapPayload, EngineSnapshot } from '../src/desktop/contracts';

const snapshot: EngineSnapshot = {
  seq: 1, isPlaying: false, currentMs: 0, totalDurationMs: 0, currentMeasure: 1,
  sustain: false, selectedMidiId: 'native', audioBackend: 'builtin',
  soundfontName: null, soundfontPath: null, pianissimoAvailable: false,
  autoCodes: [], userCodes: [], autoMidis: [], userMidis: [],
};
const boot: BootstrapPayload = {
  settings: {
    dark: false, locale: 'en', selectedSlug: '', layout: 'tkl', mode: 'full', labelMode: 'keys',
    alwaysSustain: false, showWaterfall: false, showLyrics: false, showGuide: false,
    volume: 0.85, speed: 1, transpose: 0, selectedMidiId: 'native', soundfontPath: null,
  },
  catalog: [], song: null, snapshot, migrationError: null,
  midiOutputs: [{ id: 'old', name: 'Live' }, { id: 'gone', name: 'Gone' }, { id: 'new', name: 'New' }],
};
const song = {
  id: 'song', title: 'Study', bpm: 120, timeSig: [4, 4], layout: 'tkl', mode: 'full',
  measureChords: {}, measureLyrics: {}, keymap: {}, notes: [],
};
const catalog = [{ slug: 'song', title: 'Study', isCustom: true, variants: [] }];
let imported = false;
let firstResume = true;
const calls: Array<[string, unknown]> = [];
Object.assign(window, { calls });
mockWindows('main');
mockIPC(async (cmd, args) => {
  calls.push([cmd, args]);
  switch (cmd) {
    case 'get_bootstrap':
      // A real event outruns a slower bootstrap response.
      await emit('engine-state', { ...snapshot, seq: 2, selectedMidiId: 'old' });
      return location.search === '?audioError' ? { ...boot, audioError: true } : boot;
    case 'import_song_dialog':
      if (imported) return {
        seq: 6, selected: false, slug: 'older', song: null,
        catalog: [...catalog, { slug: 'older', title: 'Older import', variants: [] }],
      };
      imported = true;
      await emit('engine-state', { ...snapshot, seq: 5, totalDurationMs: 5000 });
      return { seq: 5, selected: true, slug: 'song', song, catalog };
    case 'set_keyboard_suspended':
      if (args && 'suspended' in args && !args.suspended && firstResume) {
        firstResume = false;
        throw { code: 'Internal', message: 'private/path' };
      }
      return;
    case 'list_midi_outputs': return [];
    case 'delete_song':
      await emit('engine-state', { ...snapshot, seq: 7 });
      return { seq: 7, selected: true, slug: null, song: null, catalog: [] };
    case 'piano_note_on':
    case 'piano_note_off':
      return;
    case 'select_midi_output':
      if (args && 'id' in args && args.id === 'gone') throw { code: 'DeviceUnavailable', message: 'private/path' };
      await emit('engine-state', { ...snapshot, seq: 4, selectedMidiId: 'new' });
      return { ...snapshot, seq: 3 };
    case 'plugin:window|is_maximized': return false;
    case 'play_toggle': throw { code: 'NoSong', message: 'empty' };
    default: throw Error('Unexpected IPC command: ' + cmd);
  }
}, { shouldMockEvents: true });
