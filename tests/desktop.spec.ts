import { test, expect } from '@playwright/test';
import { createSnapshotStore } from '../src/desktop/snapshotStore';
import { connectDesktop } from '../src/desktop/session';
import type { EngineSnapshot } from '../src/desktop/contracts';
import type { PianoClient } from '../src/desktop/client';

test('late command and duplicate event keep the current snapshot object', () => {
  const store = createSnapshotStore();
  let calls = 0;
  const stop = store.subscribe(() => { calls++; });
  const latest = { seq: 5 } as EngineSnapshot;
  store.publish(latest);
  store.publish({ ...latest });
  store.publish({ ...latest, seq: 4 });
  expect(store.getSnapshot()).toBe(latest);
  stop();
  store.publish({ ...latest, seq: 6 });
  expect(calls).toBe(1);
});

test('disposing mid-registration releases the listener exactly once', async () => {
  const late = Promise.withResolvers<() => void>();
  let closed = 0;
  const client = { onState: () => late.promise } as unknown as PianoClient;
  const unexpected = () => { throw Error('callback after cleanup'); };
  const stop = connectDesktop(client, unexpected, unexpected, unexpected, unexpected);
  stop();
  stop();
  late.resolve(() => { closed++; });
  await late.promise;
  expect(closed).toBe(1);
});

test('state subscription precedes bootstrap and partial registration is torn down', async () => {
  const sequence: string[] = [];
  const client = {
    onState: async () => {
      sequence.push('state');
      return () => sequence.push('cleanup');
    },
    onLog: async () => { throw Error('registration failed'); },
    getBootstrap: async () => sequence.push('boot'),
  } as unknown as PianoClient;
  const failure = Promise.withResolvers<unknown>();
  const stop = connectDesktop(client, () => {}, () => {}, () => {}, failure.resolve);
  await failure.promise;
  stop();
  expect(sequence).toEqual(['state', 'cleanup']);
});
