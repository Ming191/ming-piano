import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { pianoEngine } from '../audio/pianoEngine';
import type { SongData } from '../types';

interface UsePlaybackOptions {
  song: SongData | null;
  speed: number;
  transpose: number;
  autoSustain: boolean;
  onAudioReady: (ready: boolean) => void;
}

export function usePlayback({ song, speed, transpose, autoSustain, onAudioReady }: UsePlaybackOptions) {
  const [isPlaying, setIsPlaying] = useState(false);
  const [currentMs, setCurrentMs] = useState(0);
  const [autoCodes, setAutoCodes] = useState<Set<string>>(new Set());
  const [autoMidis, setAutoMidis] = useState<Map<number, 'rh' | 'lh'>>(new Map());

  const stateRef = useRef({
    playing: false,
    ms: 0,
    speed: 1.0,
    lastFrame: 0,
    nextIdx: 0,
    lastMeasure: -1,
    activeAuto: new Map<number, { tOff: number; midi: number; code: string; hand: 'rh' | 'lh' }>(),
  });

  useEffect(() => {
    stateRef.current.speed = speed;
  }, [speed]);

  const totalDurationMs = useMemo(() => {
    if (!song || song.notes.length === 0) return 0;
    return Math.max(...song.notes.map((n) => n.tOff)) + 600;
  }, [song]);

  const clearActiveVoices = useCallback(() => {
    for (const id of stateRef.current.activeAuto.keys()) {
      pianoEngine.noteOff(`auto_${id}`);
    }
    stateRef.current.activeAuto.clear();
    setAutoCodes(new Set());
    setAutoMidis(new Map());
  }, []);

  const stopPlayback = useCallback(() => {
    stateRef.current.playing = false;
    stateRef.current.ms = 0;
    stateRef.current.nextIdx = 0;
    clearActiveVoices();
    setIsPlaying(false);
    setCurrentMs(0);
  }, [clearActiveVoices]);

  useEffect(() => {
    if (!isPlaying || !song) return;
    let rafId = 0;
    let lastUiSync = 0;
    stateRef.current.lastFrame = performance.now();

    const tick = (now: number) => {
      const st = stateRef.current;
      if (!st.playing) return;
      const dt = Math.min(80, now - st.lastFrame) * st.speed;
      st.lastFrame = now;
      st.ms += dt;

      let visualChanged = false;
      for (const [id, active] of st.activeAuto.entries()) {
        if (st.ms >= active.tOff) {
          pianoEngine.noteOff(`auto_${id}`);
          st.activeAuto.delete(id);
          visualChanged = true;
        }
      }

      const notes = song.notes;
      while (st.nextIdx < notes.length && notes[st.nextIdx].tOn <= st.ms) {
        const n = notes[st.nextIdx];
        if (st.ms - n.tOn < 250) {
          if (autoSustain && st.lastMeasure !== -1 && n.measure !== st.lastMeasure) {
            pianoEngine.rePedal();
          }
          st.lastMeasure = n.measure;
          const playMidi = Math.max(21, Math.min(108, n.midi + transpose));
          pianoEngine.noteOn(`auto_${st.nextIdx}`, playMidi, n.vel);
          st.activeAuto.set(st.nextIdx, {
            tOff: n.tOff,
            midi: playMidi,
            code: n.webCode,
            hand: n.hand === 0 ? 'rh' : 'lh',
          });
          visualChanged = true;
        }
        st.nextIdx += 1;
      }

      if (visualChanged) {
        const nextCodes = new Set<string>();
        const nextMidis = new Map<number, 'rh' | 'lh'>();
        for (const a of st.activeAuto.values()) {
          if (a.code) nextCodes.add(a.code);
          nextMidis.set(a.midi, a.hand);
        }
        setAutoCodes(nextCodes);
        setAutoMidis(nextMidis);
      }

      if (visualChanged || now - lastUiSync >= 250) {
        lastUiSync = now;
        setCurrentMs(st.ms);
      }

      if (st.nextIdx >= notes.length && st.activeAuto.size === 0 && st.ms >= totalDurationMs) {
        stopPlayback();
        return;
      }
      rafId = requestAnimationFrame(tick);
    };

    rafId = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(rafId);
  }, [isPlaying, song, transpose, autoSustain, totalDurationMs, stopPlayback]);

  const togglePlay = useCallback(async () => {
    await pianoEngine.ensureReady(onAudioReady);
    const st = stateRef.current;
    if (st.playing) {
      st.playing = false;
      clearActiveVoices();
      setIsPlaying(false);
    } else {
      st.playing = true;
      st.lastFrame = performance.now();
      setIsPlaying(true);
    }
  }, [clearActiveVoices, onAudioReady]);

  const jumpToMs = useCallback(
    async (targetMs: number) => {
      if (!song) return;
      await pianoEngine.ensureReady(onAudioReady);
      const st = stateRef.current;
      clearActiveVoices();
      st.ms = Math.max(0, targetMs);
      let idx = 0;
      while (idx < song.notes.length && song.notes[idx].tOn < st.ms) {
        idx++;
      }
      st.nextIdx = idx;
      st.lastFrame = performance.now();
      setCurrentMs(st.ms);
      if (!st.playing) {
        st.playing = true;
        setIsPlaying(true);
      }
    },
    [song, clearActiveVoices, onAudioReady]
  );

  const getPlaybackMs = useCallback(() => stateRef.current.ms, []);

  return {
    isPlaying,
    currentMs,
    totalDurationMs,
    autoCodes,
    autoMidis,
    getPlaybackMs,
    togglePlay,
    stopPlayback,
    jumpToMs,
  };
}
