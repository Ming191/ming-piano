export type LogLevel = 'info' | 'input' | 'audio' | 'warn' | 'error';

export interface DebugLogEntry {
  id: number;
  ts: string;
  dtMs: number;
  level: LogLevel;
  event: string;
  detail: string;
}

type Listener = (entries: DebugLogEntry[]) => void;

class DebugLogger {
  private entries: DebugLogEntry[] = [];
  private listeners = new Set<Listener>();
  private seq = 0;
  private startPerf = performance.now();

  public log(level: LogLevel, event: string, detail: string): void {
    if (this.listeners.size === 0) return;
    const now = new Date();
    const ts = `${now.getMinutes().toString().padStart(2, '0')}:${now.getSeconds().toString().padStart(2, '0')}.${now.getMilliseconds().toString().padStart(3, '0')}`;
    const entry: DebugLogEntry = {
      id: ++this.seq,
      ts,
      dtMs: Math.round(performance.now() - this.startPerf),
      level,
      event,
      detail,
    };
    this.entries = [entry, ...this.entries].slice(0, 150);
    for (const fn of this.listeners) {
      fn(this.entries);
    }
  }

  public getEntries(): DebugLogEntry[] {
    return this.entries;
  }

  public clear(): void {
    this.entries = [];
    for (const fn of this.listeners) {
      fn(this.entries);
    }
  }

  public subscribe(fn: Listener): () => void {
    this.listeners.add(fn);
    fn(this.entries);
    return () => this.listeners.delete(fn);
  }
}

export const debugLog = new DebugLogger();
