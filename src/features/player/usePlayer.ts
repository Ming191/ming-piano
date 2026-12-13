import { useCallback, useLayoutEffect, useRef } from 'react';
import { pianoClient } from '../../desktop/client';
import type { EngineSnapshot } from '../../desktop/contracts';
import type { Publish } from '../../desktop/snapshotStore';
import type { Report } from '../../app/notices';

export function usePlayer(snapshot: EngineSnapshot, speed: number, publish: Publish, report: Report) {
  const { currentMs, totalDurationMs, isPlaying } = snapshot;
  const clock = useRef({ currentMs, totalDurationMs, isPlaying, speed, since: 0 });
  useLayoutEffect(() => {
    clock.current = { currentMs, totalDurationMs, isPlaying, speed, since: performance.now() };
  }, [currentMs, totalDurationMs, isPlaying, speed]);

  // Interpolate only for drawing. Audio timing belongs to the Rust engine.
  const getPlaybackMs = useCallback(() => {
    const c = clock.current;
    const elapsed = Math.max(0, performance.now() - c.since);
    return c.isPlaying ? Math.min(c.totalDurationMs, c.currentMs + elapsed * c.speed) : c.currentMs;
  }, []);
  return {
    getPlaybackMs,
    toggle: () => void pianoClient.playToggle().then(publish).catch(error => report('playFailed', error)),
    seek: (ms: number) => pianoClient.seekMs(ms).then(publish).catch(error => report('seekFailed', error)),
  };
}
