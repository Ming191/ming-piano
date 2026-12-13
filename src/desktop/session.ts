import type { PianoClient } from './client';
import type { BootstrapPayload, LogEventPayload } from './contracts';
import type { Publish } from './snapshotStore';

// Register before bootstrap. A delayed registration owns its own cleanup,
// even if React StrictMode has already disposed this session.
export function connectDesktop(
  client: PianoClient,
  publish: Publish,
  ready: (boot: BootstrapPayload) => void,
  log: (entry: LogEventPayload) => void,
  failed: (error: unknown) => void,
) {
  let active = true;
  const subscriptions: Array<() => void> = [];
  function close() {
    active = false;
    for (const stop of subscriptions.splice(0)) stop();
  }
  async function start() {
    const stopState = await client.onState(s => { if (active) publish(s); });
    if (!active) return stopState();
    subscriptions.push(stopState);
    const stopLog = await client.onLog(e => { if (active) log(e); });
    if (!active) return stopLog();
    subscriptions.push(stopLog);
    const boot = await client.getBootstrap();
    if (active) {
      publish(boot.snapshot);
      ready(boot);
    }
  }
  void start().catch(error => {
    if (active) {
      close();
      failed(error);
    }
  });
  return close;
}
