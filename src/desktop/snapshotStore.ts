import type { EngineSnapshot } from './contracts';

// Both event delivery and command completion can race. Only Rust issues seq.
export function createSnapshotStore() {
  let current: EngineSnapshot | null = null;
  const subscribers = new Set<() => void>();
  return {
    getSnapshot: () => current,
    subscribe(callback: () => void) {
      subscribers.add(callback);
      return () => { subscribers.delete(callback); };
    },
    publish(next: EngineSnapshot) {
      if (current && next.seq <= current.seq) return;
      current = next;
      subscribers.forEach(notify => notify());
    },
  };
}

export type Publish = (snapshot: EngineSnapshot) => void;
