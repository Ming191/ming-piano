import { useCallback, useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore } from 'react';
import { pianoClient } from '../desktop/client';
import { connectDesktop } from '../desktop/session';
import { createSnapshotStore } from '../desktop/snapshotStore';
import type { BootstrapPayload, EngineSnapshot } from '../desktop/contracts';
import { debugLog } from '../utils/debugLog';
import type { Report } from './notices';

export function useDesktop(report: Report) {
  const [boot, setBoot] = useState<BootstrapPayload | null>(null);
  const [store] = useState(createSnapshotStore);
  const snapshot = useSyncExternalStore(store.subscribe, store.getSnapshot);
  const pendingUiTraces = useRef<{ trace: NonNullable<EngineSnapshot['keyTrace']>; seq: number; ipcMs: number; received: number }[]>([]);

  const applySnapshot = useCallback((snap: EngineSnapshot) => {
    if (snap.keyTrace) {
      const trace = snap.keyTrace;
      const ipcMs = Date.now() - trace.sentMs;
      if (snap.seq <= (store.getSnapshot()?.seq ?? -1)) {
        void pianoClient.keyUiTrace(trace.id, snap.seq, ipcMs, 'stale').catch(() => {});
      } else {
        pendingUiTraces.current.push({ trace, seq: snap.seq, ipcMs, received: performance.now() });
      }
    }
    store.publish(snap);
  }, [store]);

  useLayoutEffect(() => {
    if (!snapshot || !pendingUiTraces.current.length) return;
    const traces = pendingUiTraces.current.filter(({ seq }) => seq <= snapshot.seq);
    pendingUiTraces.current = pendingUiTraces.current.filter(({ seq }) => seq > snapshot.seq);
    const committed = performance.now();
    for (const { trace, seq, ipcMs, received } of traces) {
      const selector = `[data-key-code="${CSS.escape(trace.code)}"]`;
      const active = document.querySelector(selector)?.getAttribute('data-key-active');
      const status = seq !== snapshot.seq ? 'coalesced' : active === undefined ? 'missing-key' : 'committed';
      requestAnimationFrame(() => {
        const frameActive = document.querySelector(selector)?.getAttribute('data-key-active');
        void pianoClient.keyUiTrace(trace.id, seq, ipcMs, status, committed - received,
          performance.now() - committed, frameActive === undefined ? undefined : frameActive === 'true').catch(() => {});
      });
    }
  }, [snapshot]);

  useEffect(() => connectDesktop(pianoClient, applySnapshot, payload => {
    setBoot(payload);
    if (payload.migrationError) report('migrationFailed');
    else if (payload.audioError) report('audioUnavailable');
  }, entry => {
    debugLog.log(entry.level, entry.event, entry.detail);
    if (entry.event === 'settings-save') report('settingsNotPersisted');
    else if (entry.level === 'error') report('audioUnavailable');
  }, error => report('startupFailed', error)), [applySnapshot, report]);

  return { boot, snapshot, publish: applySnapshot };
}
