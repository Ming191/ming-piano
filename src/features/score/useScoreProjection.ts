import { useMemo } from 'react';
import type { EngineSnapshot, LabelMode, SongData } from '../../desktop/contracts';
import { formatScoreNote } from '../../utils/keyFormat';

export function useScoreProjection(song: SongData | null, snapshot: EngineSnapshot, labelMode: LabelMode) {
  const combinedCodes = useMemo(() => {
    const set = new Set(snapshot.userCodes);
    for (const c of snapshot.autoCodes) set.add(c);
    return set;
  }, [snapshot.userCodes, snapshot.autoCodes]);

  const combinedMidis = useMemo(() => {
    const map = new Map<number, 'rh' | 'lh' | 'user'>();
    for (const { midi, hand } of snapshot.autoMidis) {
      map.set(midi, hand === 0 ? 'rh' : 'lh');
    }
    for (const m of snapshot.userMidis) {
      map.set(m, 'user');
    }
    return map;
  }, [snapshot.autoMidis, snapshot.userMidis]);

  const upcomingCue = useMemo(() => {
    if (!song || song.notes.length === 0) return [] as string[];
    const cues: string[] = [];
    for (const n of song.notes) {
      if (n.tOn > snapshot.currentMs + 900 || cues.length === 6) break;
      if (!n.tiedFromPrevious && n.tOn >= snapshot.currentMs) {
        cues.push(formatScoreNote(labelMode, n));
      }
    }
    return cues;
  }, [song, snapshot.currentMs, labelMode]);

  const currentChords = song?.measureChords[String(snapshot.currentMeasure)] ?? [];
  const currentLyric = song?.measureLyrics[String(snapshot.currentMeasure)] ?? '';
  return { combinedCodes, combinedMidis, upcomingCue, currentChords, currentLyric };
}
