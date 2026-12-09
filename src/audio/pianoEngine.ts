import { SplendidGrandPiano } from 'smplr';
import { midiOut } from './midiOut';
import { debugLog } from '../utils/debugLog';

interface VoiceHandle {
  midi: number;
  source: 'steinway' | 'fallback' | 'midi';
  stop: () => void;
}

class PianoAudioEngine {
  private ctx: AudioContext | null = null;
  private piano: SplendidGrandPiano | null = null;
  private ready = false;
  private loadingPromise: Promise<void> | null = null;
  private activeNotes = new Map<string, VoiceHandle[]>();
  private sustainedNotes = new Set<VoiceHandle>();
  private sustainActive = false;
  private volume = 100; // 0..127
  private voiceSeq = 0;

  public getStats() {
    let activeVoices = 0;
    for (const list of this.activeNotes.values()) {
      activeVoices += list.length;
    }
    return {
      ctxState: this.ctx?.state ?? 'uninitialized',
      ready: this.ready,
      activeVoices,
      sustainedVoices: this.sustainedNotes.size,
    };
  }

  public async ensureReady(onStatus?: (ready: boolean) => void): Promise<void> {
    if (!this.ctx) {
      this.ctx = new AudioContext({ latencyHint: 'interactive' });
      debugLog.log('audio', 'AudioContext', `created (sampleRate=${this.ctx.sampleRate}, baseLatency=${Math.round((this.ctx.baseLatency || 0) * 1000)}ms)`);
    }
    if (this.ctx.state === 'suspended') {
      await this.ctx.resume();
      debugLog.log('audio', 'AudioContext', `resumed -> ${this.ctx.state}`);
    }
    if (this.ready) {
      onStatus?.(true);
      return;
    }
    if (!this.loadingPromise) {
      debugLog.log('audio', 'SteinwayLoad', 'loading SplendidGrandPiano samples...');
      this.piano = new SplendidGrandPiano(this.ctx, { volume: this.volume });
      this.loadingPromise = this.piano.load
        .then(() => {
          this.ready = true;
          debugLog.log('audio', 'SteinwayLoad', 'ready!');
          onStatus?.(true);
        })
        .catch((err) => {
          this.ready = false;
          debugLog.log('warn', 'SteinwayLoad', `failed: ${String(err)}`);
          onStatus?.(false);
        });
    }
    await this.loadingPromise;
  }

  public setVolume(vol: number): void {
    this.volume = Math.max(0, Math.min(127, Math.round(vol)));
    if (this.piano) {
      this.piano.output.setVolume(this.volume);
    }
    midiOut.setVolume(this.volume);
  }

  public setSustain(active: boolean): void {
    if (this.sustainActive === active) return;
    this.sustainActive = active;
    debugLog.log('audio', 'Sustain', active ? 'ON' : `OFF (releasing ${this.sustainedNotes.size} voices)`);
    if (midiOut.isActive()) {
      midiOut.setSustain(active);
    }
    if (this.piano && this.ready) {
      try {
        this.piano.setCC(64, active ? 127 : 0);
      } catch {
        // ignore
      }
    }
    if (!active) {
      for (const handle of this.sustainedNotes) {
        handle.stop();
      }
      this.sustainedNotes.clear();
    }
  }

  public rePedal(): void {
    if (!this.sustainActive) return;
    if (midiOut.isActive()) {
      midiOut.setSustain(false);
      midiOut.setSustain(true);
    }
    for (const handle of this.sustainedNotes) {
      handle.stop();
    }
    this.sustainedNotes.clear();
    if (this.piano && this.ready) {
      try {
        this.piano.setCC(64, 0);
        this.piano.setCC(64, 127);
      } catch {
        // ignore
      }
    }
  }

  public noteOn(id: string, midi: number, velocity = 96): void {
    if (!this.ctx) {
      this.ctx = new AudioContext({ latencyHint: 'interactive' });
      debugLog.log('audio', 'AudioContext', `lazy created (${this.ctx.state})`);
    }
    if (this.ctx.state === 'suspended') {
      void this.ctx.resume();
    }
    if (!this.piano && !this.loadingPromise) {
      void this.ensureReady();
    }

    let handle: VoiceHandle;
    if (midiOut.isActive()) {
      const vel = Math.max(1, Math.min(127, velocity));
      midiOut.noteOn(midi, vel);
      handle = {
        midi,
        source: 'midi',
        stop: () => midiOut.noteOff(midi),
      };
    } else if (this.piano && this.ready) {
      const uniqueStopId = `${id}#${++this.voiceSeq}`;
      const noteHandle = this.piano.start({
        note: midi,
        velocity: Math.max(1, Math.min(127, velocity)),
        stopId: uniqueStopId,
      });
      handle = {
        midi,
        source: 'steinway',
        stop: () => {
          try {
            noteHandle();
          } catch {
            // ignore
          }
        },
      };
    } else {
      const osc = this.ctx.createOscillator();
      const gain = this.ctx.createGain();
      const freq = 440 * Math.pow(2, (midi - 69) / 12);
      osc.type = 'triangle';
      osc.frequency.setValueAtTime(freq, this.ctx.currentTime);
      const amp = (velocity / 127) * (this.volume / 127) * 0.25;
      gain.gain.setValueAtTime(0.001, this.ctx.currentTime);
      gain.gain.exponentialRampToValueAtTime(Math.max(0.002, amp), this.ctx.currentTime + 0.012);
      gain.gain.exponentialRampToValueAtTime(0.001, this.ctx.currentTime + 1.4);
      osc.connect(gain);
      gain.connect(this.ctx.destination);
      osc.start();
      handle = {
        midi,
        source: 'fallback',
        stop: () => {
          try {
            const now = this.ctx?.currentTime ?? 0;
            gain.gain.cancelScheduledValues(now);
            gain.gain.exponentialRampToValueAtTime(0.0001, now + 0.08);
            osc.stop(now + 0.09);
          } catch {
            // ignore
          }
        },
      };
    }

    const list = this.activeNotes.get(id) ?? [];
    if (list.length >= 4) {
      const oldest = list.shift();
      oldest?.stop();
    }
    list.push(handle);
    this.activeNotes.set(id, list);
    debugLog.log(
      'audio',
      'noteOn',
      `id=${id} midi=${midi} vel=${velocity} src=${handle.source} ctx=${this.ctx.state} voices=${list.length}`
    );
  }

  public noteOff(id: string): void {
    const list = this.activeNotes.get(id);
    if (!list || list.length === 0) {
      debugLog.log('warn', 'noteOff-miss', `id=${id} (no active voice)`);
      return;
    }
    const handle = list.shift()!;
    if (list.length === 0) {
      this.activeNotes.delete(id);
    }
    if (this.sustainActive && handle.source !== 'midi') {
      this.sustainedNotes.add(handle);
      debugLog.log('audio', 'noteOff->sustain', `id=${id} midi=${handle.midi} held=${this.sustainedNotes.size}`);
    } else {
      handle.stop();
      debugLog.log('audio', 'noteOff', `id=${id} midi=${handle.midi}`);
    }
  }

  public panic(): void {
    for (const list of this.activeNotes.values()) {
      for (const h of list) h.stop();
    }
    this.activeNotes.clear();
    for (const h of this.sustainedNotes) h.stop();
    this.sustainedNotes.clear();
    this.piano?.stop();
    midiOut.panic();
    debugLog.log('warn', 'Panic', 'stopped all active & sustained voices');
  }
}

export const pianoEngine = new PianoAudioEngine();
