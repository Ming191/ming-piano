import { invoke } from '@tauri-apps/api/core';
import { debugLog } from '../utils/debugLog';

export interface MidiOutputInfo {
  id: string;
  name: string;
}

function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

class MidiOutManager {
  private access: MIDIAccess | null = null;
  private selectedId: string | null = null;
  private cachedOutputs: MidiOutputInfo[] = [];
  private listeners = new Set<(outputs: MidiOutputInfo[]) => void>();

  public isSupported(): boolean {
    if (isTauriRuntime()) return true;
    return typeof navigator !== 'undefined' && typeof navigator.requestMIDIAccess === 'function';
  }

  public async refresh(): Promise<MidiOutputInfo[]> {
    if (isTauriRuntime()) {
      try {
        const list = await invoke<MidiOutputInfo[]>('list_midi_outputs');
        this.cachedOutputs = list;
        debugLog.log('audio', 'TauriMIDI', `detected ${list.length} output(s): ${list.map((o) => o.name).join(', ') || 'none'}`);
        this.notify();
        return list;
      } catch (err) {
        debugLog.log('warn', 'TauriMIDI', `error: ${String(err)}`);
        return [];
      }
    }

    if (!this.isSupported()) return [];
    try {
      if (!this.access) {
        this.access = await navigator.requestMIDIAccess({ sysex: false });
        this.access.onstatechange = () => {
          this.notify();
        };
      }
      const list = this.getOutputs();
      debugLog.log('audio', 'WebMIDI', `detected ${list.length} output(s): ${list.map((o) => o.name).join(', ') || 'none'}`);
      this.notify();
      return list;
    } catch (err) {
      debugLog.log('warn', 'WebMIDI', `unavailable: ${String(err)}`);
      return [];
    }
  }

  public getOutputs(): MidiOutputInfo[] {
    if (isTauriRuntime()) return this.cachedOutputs;
    if (!this.access) return [];
    const list: MidiOutputInfo[] = [];
    this.access.outputs.forEach((out) => {
      list.push({
        id: out.id,
        name: out.name || `MIDI Out (${out.id})`,
      });
    });
    return list;
  }

  public subscribe(fn: (outputs: MidiOutputInfo[]) => void): () => void {
    this.listeners.add(fn);
    fn(this.getOutputs());
    return () => this.listeners.delete(fn);
  }

  private notify(): void {
    const outputs = this.getOutputs();
    for (const fn of this.listeners) {
      fn(outputs);
    }
  }

  public selectOutput(id: string | null): void {
    if (this.selectedId && this.selectedId !== id) {
      this.panic();
    }
    this.selectedId = id;
    if (isTauriRuntime()) {
      void invoke('select_midi_output', { portId: id }).catch((err) => {
        debugLog.log('warn', 'TauriMIDI', `select failed: ${String(err)}`);
      });
    }
    debugLog.log('audio', 'MidiOutSelect', id ? `active=${id}` : 'switched to WebAudio');
  }

  public getSelectedId(): string | null {
    return this.selectedId;
  }

  private getActivePort(): MIDIOutput | null {
    if (!this.access || !this.selectedId) return null;
    return this.access.outputs.get(this.selectedId) ?? null;
  }

  public isActive(): boolean {
    if (isTauriRuntime()) return this.selectedId !== null;
    return this.getActivePort() !== null;
  }

  public noteOn(midi: number, velocity: number): void {
    const note = Math.max(0, Math.min(127, Math.round(midi)));
    const vel = Math.max(1, Math.min(127, Math.round(velocity)));
    if (isTauriRuntime()) {
      if (this.selectedId) void invoke('midi_note_on', { midi: note, velocity: vel });
      return;
    }
    this.getActivePort()?.send([0x90, note, vel]);
  }

  public noteOff(midi: number): void {
    const note = Math.max(0, Math.min(127, Math.round(midi)));
    if (isTauriRuntime()) {
      if (this.selectedId) void invoke('midi_note_off', { midi: note });
      return;
    }
    this.getActivePort()?.send([0x80, note, 0]);
  }

  public setSustain(active: boolean): void {
    if (isTauriRuntime()) {
      if (this.selectedId) void invoke('midi_sustain', { active });
      return;
    }
    this.getActivePort()?.send([0xb0, 64, active ? 127 : 0]);
  }

  public setVolume(vol: number): void {
    const v = Math.max(0, Math.min(127, Math.round(vol)));
    if (isTauriRuntime()) {
      if (this.selectedId) void invoke('midi_volume', { volume: v });
      return;
    }
    this.getActivePort()?.send([0xb0, 7, v]);
  }

  public panic(): void {
    if (isTauriRuntime()) {
      if (this.selectedId) void invoke('midi_panic');
      return;
    }
    const port = this.getActivePort();
    if (!port) return;
    port.send([0xb0, 64, 0]);
    port.send([0xb0, 123, 0]);
  }
}

export const midiOut = new MidiOutManager();
