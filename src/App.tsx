import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { AnimatePresence, MotionConfig } from 'framer-motion';
import { Keyboard } from 'lucide-react';
import { engineClient } from './bridge/engineClient';
import { DebugPanel } from './components/DebugPanel';
import { HeaderBar } from './components/HeaderBar';
import { LyricBanner } from './components/LyricBanner';
import { MeasureGuide } from './components/MeasureGuide';
import { PcKeyboard } from './components/PcKeyboard';
import { PianoKeys } from './components/PianoKeys';
import { PianoWaterfall } from './components/PianoWaterfall';
import { PlayerBar } from './components/PlayerBar';
import { SettingsModal } from './components/SettingsModal';
import { useKeyboardInput } from './hooks/useKeyboardInput';
import { getStrings, type I18nStrings } from './i18n';
import { debugLog } from './utils/debugLog';
import { formatKeyLabel } from './utils/keyFormat';
import type {
  AppSettings,
  EngineSnapshot,
  LayoutMode,
  MidiOutputInfo,
  PlayMode,
  SettingsPatch,
  SongCatalogItem,
  SongData,
} from './types';

const DEFAULT_SETTINGS: AppSettings = {
  dark: false,
  locale: 'vi',
  selectedSlug: 'camonnguoidathuccungtoi',
  layout: 'tkl',
  mode: 'full',
  showNoteNames: false,
  alwaysSustain: false,
  showWaterfall: true,
  showLyrics: true,
  showGuide: true,
  volume: 0.85,
  speed: 1.0,
  transpose: 0,
  selectedMidiId: 'native',
  soundfontPath: null,
};

const DEFAULT_SNAPSHOT: EngineSnapshot = {
  seq: 0,
  isPlaying: false,
  currentMs: 0,
  totalDurationMs: 0,
  currentMeasure: 1,
  sustain: false,
  audioBackend: 'builtin',
  soundfontName: null,
  pianissimoAvailable: false,
  autoCodes: [],
  autoMidis: [],
  userCodes: [],
  userMidis: [],
};

export function App() {
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [catalog, setCatalog] = useState<SongCatalogItem[]>([]);
  const [song, setSong] = useState<SongData | null>(null);
  const [midiOutputs, setMidiOutputs] = useState<MidiOutputInfo[]>([]);
  const [snapshot, setSnapshot] = useState<EngineSnapshot>(DEFAULT_SNAPSHOT);
  const [showDebug, setShowDebug] = useState(false);
  const [showSettings, setShowSettings] = useState(false);
  const [notice, setNotice] = useState<{ key: keyof I18nStrings; detail: string } | null>(null);
  const settingsWrites = useRef(Promise.resolve());
  const lastSeqRef = useRef(0);
  const pendingUiTraces = useRef<{ trace: NonNullable<EngineSnapshot['keyTrace']>; seq: number; ipcMs: number; received: number }[]>([]);

  const applySnapshot = useCallback((snap: EngineSnapshot) => {
    if (snap.keyTrace) {
      const trace = snap.keyTrace;
      const ipcMs = Date.now() - trace.sentMs;
      if (snap.seq <= lastSeqRef.current) {
        void engineClient.keyUiTrace(trace.id, snap.seq, ipcMs, 'stale').catch(() => {});
      } else {
        pendingUiTraces.current.push({ trace, seq: snap.seq, ipcMs, received: performance.now() });
      }
    }
    if (snap.seq <= lastSeqRef.current) return;
    lastSeqRef.current = snap.seq;
    setSnapshot(snap);
  }, []);

  useLayoutEffect(() => {
    if (!pendingUiTraces.current.length) return;
    const traces = pendingUiTraces.current.filter(({ seq }) => seq <= snapshot.seq);
    pendingUiTraces.current = pendingUiTraces.current.filter(({ seq }) => seq > snapshot.seq);
    const committed = performance.now();
    for (const { trace, seq, ipcMs, received } of traces) {
      const selector = `[data-key-code="${CSS.escape(trace.code)}"]`;
      const active = document.querySelector(selector)?.getAttribute('data-key-active');
      const status = seq !== snapshot.seq ? 'coalesced' : active === undefined ? 'missing-key' : 'committed';
      requestAnimationFrame(() => {
        const frameActive = document.querySelector(selector)?.getAttribute('data-key-active');
        void engineClient.keyUiTrace(trace.id, seq, ipcMs, status, committed - received,
          performance.now() - committed, frameActive === undefined ? undefined : frameActive === 'true').catch(() => {});
      });
    }
  }, [snapshot.seq]);

  // Interpolation clock ref so 60-144Hz Canvas Waterfall stays buttery smooth
  // between 60Hz Rust engine snapshots.
  const clockRef = useRef({
    ms: 0,
    perfNow: 0,
    isPlaying: false,
    speed: 1.0,
    totalDurationMs: 0,
  });

  useEffect(() => {
    clockRef.current = {
      ms: snapshot.currentMs,
      perfNow: performance.now(),
      isPlaying: snapshot.isPlaying,
      speed: settings.speed,
      totalDurationMs: snapshot.totalDurationMs,
    };
  }, [snapshot.currentMs, snapshot.isPlaying, snapshot.totalDurationMs, settings.speed]);

  const getPlaybackMs = useCallback(() => {
    const c = clockRef.current;
    if (!c.isPlaying) return c.ms;
    const elapsed = (performance.now() - c.perfNow) * c.speed;
    return Math.min(c.totalDurationMs, c.ms + Math.max(0, elapsed));
  }, []);

  useKeyboardInput(song?.keymap);

  useEffect(() => {
    document.documentElement.classList.toggle('dark', settings.dark);
  }, [settings.dark]);

  useEffect(() => {
    let active = true;
    void engineClient.getBootstrap().then((boot) => {
      if (!active) return;
      setSettings(boot.settings);
      setCatalog(boot.catalog);
      setSong(boot.song);
      setMidiOutputs(boot.midiOutputs);
      if (boot.migrationError) setNotice({ key: 'migrationFailed', detail: boot.migrationError });
      applySnapshot(boot.snapshot);
    });

    const unlistenState = engineClient.onState((snap) => {
      if (active) applySnapshot(snap);
    });
    const unlistenLog = engineClient.onLog((entry) => {
      debugLog.log(entry.level, entry.event, entry.detail);
      if (active && entry.event === 'settings-save') {
        setNotice({ key: 'settingsSaveFailed', detail: entry.detail });
      }
    });

    return () => {
      active = false;
      void unlistenState.then((u) => u());
      void unlistenLog.then((u) => u());
    };
  }, [applySnapshot]);

  const patchSettings = useCallback((patch: SettingsPatch) => {
    settingsWrites.current = settingsWrites.current.then(async () => {
      try {
        const saved = await engineClient.updateSettings(patch);
        const changed = Object.fromEntries(Object.keys(patch).map((key) => [key, saved[key as keyof AppSettings]]));
        setSettings((prev) => ({ ...prev, ...changed }));
      } catch (error) {
        setNotice({ key: 'settingsSaveFailed', detail: String(error) });
      }
    });
    return settingsWrites.current;
  }, []);

  const handleSelectSong = useCallback(
    (slug: string, layout: LayoutMode, mode: PlayMode) => {
      void engineClient
        .selectSong(slug, layout, mode)
        .then((res) => {
          setSettings((prev) => ({ ...prev, selectedSlug: slug, layout, mode }));
          setSong(res.song);
        })
        .catch((error) => setNotice({ key: 'songLoadFailed', detail: String(error) }));
    },
    [],
  );

  const handleSelectMidiOutput = useCallback(
    (val: string) => {
      if (val === '__refresh__') {
        void engineClient.listMidiOutputs().then(setMidiOutputs);
        return;
      }
      setSettings((prev) => ({ ...prev, selectedMidiId: val }));
      void engineClient.selectMidiOutput(val).then(applySnapshot).catch(() => {});
    },
    [applySnapshot],
  );

  const handleLoadSoundfont = useCallback(
    async (chooseFile: boolean) => {
      const result = await engineClient.loadSoundfont(chooseFile);
      if (!result) return;
      const [snap, path] = result;
      applySnapshot(snap);
      setSettings((prev) => ({ ...prev, soundfontPath: path }));
    },
    [applySnapshot],
  );

  const handleImportSong = useCallback(() => {
    void engineClient
      .importSongDialog()
      .then((res) => {
        if (!res) return;
        setCatalog(res.catalog);
        setSong(res.song);
        setSettings((prev) => ({ ...prev, selectedSlug: res.slug }));
      })
      .catch((error) => setNotice({ key: 'importFailed', detail: String(error) }));
  }, []);

  const handleDeleteSong = useCallback((slug: string) => {
    void engineClient
      .deleteSong(slug)
      .then((res) => {
        setCatalog(res.catalog);
        setSong(res.song);
        setSettings((prev) => ({ ...prev, selectedSlug: res.slug }));
      })
      .catch(() => {});
  }, []);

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
      if (!n.tiedFromPrevious && n.tOn >= snapshot.currentMs && n.tOn <= snapshot.currentMs + 900 && cues.length < 6) {
        cues.push(formatKeyLabel(n.keyLabel));
      }
    }
    return cues;
  }, [song, snapshot.currentMs]);

  const currentChords = song?.measureChords[String(snapshot.currentMeasure)] ?? [];
  const currentLyric = song?.measureLyrics[String(snapshot.currentMeasure)] ?? '';
  const t = getStrings(settings.locale);

  return (
    <MotionConfig reducedMotion="user">
      <div
        className="h-screen w-screen overflow-hidden flex flex-col"
        onContextMenu={(e) => {
          const tag = (e.target as HTMLElement | null)?.tagName;
          if (tag !== 'INPUT' && tag !== 'TEXTAREA') {
            e.preventDefault();
          }
        }}
      >
        <HeaderBar
          audioBackend={snapshot.audioBackend}
          soundfontName={snapshot.soundfontName}
          pianissimoAvailable={snapshot.pianissimoAvailable}
          midiOutputs={midiOutputs}
          selectedMidiId={settings.selectedMidiId}
          onSelectMidiOutput={handleSelectMidiOutput}
          catalog={catalog}
          selectedSlug={settings.selectedSlug}
          onSelectSlug={(slug) => handleSelectSong(slug, settings.layout, settings.mode)}
          onImportSong={handleImportSong}
          onDeleteSong={handleDeleteSong}
          showGuide={settings.showGuide}
          onToggleGuide={() => patchSettings({ showGuide: !settings.showGuide })}
          onOpenSettings={() => setShowSettings(true)}
          dark={settings.dark}
          onToggleDark={() => patchSettings({ dark: !settings.dark })}
          t={t}
        />

        {notice && (
          <div className="fixed top-14 left-1/2 z-[60] flex w-[min(90vw,44rem)] -translate-x-1/2 items-start gap-3 rounded-xl border px-4 py-3 shadow-lg"
            style={{ background: 'var(--md-surface-low)', color: 'var(--md-on-surface)', borderColor: 'var(--md-outline-variant)' }}>
            <div role="alert" className="min-w-0 flex-1 break-words text-sm">
              <strong>{t[notice.key]}</strong>: {notice.detail}
            </div>
            <button type="button" className="text-sm underline" onClick={() => setNotice(null)}>{t.close}</button>
          </div>
        )}

        <SettingsModal
          open={showSettings}
          onClose={() => setShowSettings(false)}
          locale={settings.locale}
          onChangeLocale={(locale) => patchSettings({ locale })}
          layout={settings.layout}
          onChangeLayout={(layout) => handleSelectSong(settings.selectedSlug, layout, settings.mode)}
          mode={settings.mode}
          onChangeMode={(mode) => handleSelectSong(settings.selectedSlug, settings.layout, mode)}
          showNoteNames={settings.showNoteNames}
          onToggleNoteNames={() => patchSettings({ showNoteNames: !settings.showNoteNames })}
          alwaysSustain={settings.alwaysSustain}
          onToggleSustain={() => patchSettings({ alwaysSustain: !settings.alwaysSustain })}
          showWaterfall={settings.showWaterfall}
          onToggleWaterfall={() => patchSettings({ showWaterfall: !settings.showWaterfall })}
          showLyrics={settings.showLyrics}
          onToggleLyrics={() => patchSettings({ showLyrics: !settings.showLyrics })}
          showDebug={showDebug}
          onToggleDebug={() => setShowDebug((v) => !v)}
          soundfontPath={settings.soundfontPath}
          onLoadSoundfont={handleLoadSoundfont}
          t={t}
        />

        <AnimatePresence>
          {showDebug && (
            <div className="shrink-0 px-4 pt-3">
              <DebugPanel
                audioBackend={snapshot.audioBackend}
                soundfontName={snapshot.soundfontName}
                sustain={snapshot.sustain}
                t={t}
                onClose={() => setShowDebug(false)}
              />
            </div>
          )}
        </AnimatePresence>

        {/* Main Desktop Workspace (fills remaining viewport, never scrolls page) */}
        <div className="flex-1 min-h-0 flex overflow-hidden">
          {/* Left Main Stage: Lyrics + PC Keyboard + Flex Waterfall + Piano */}
          <main className="flex-1 min-w-0 min-h-0 flex flex-col gap-3 p-3.5 overflow-hidden">
            {settings.showLyrics && (
              <div className="shrink-0">
                <LyricBanner lyric={currentLyric} />
              </div>
            )}

            {song && (
              <div
                className="shrink-0"
                role="group"
                aria-label={t.pianoKeyboard}
              >
                <PcKeyboard
                  layout={settings.layout}
                  keymap={song.keymap}
                  activeCodes={combinedCodes}
                  sustain={snapshot.sustain}
                  showNoteNames={settings.showNoteNames}
                  onPressKey={(code) => void engineClient.pcKeyDown(code)}
                  onReleaseKey={(code) => void engineClient.pcKeyUp(code)}
                />
              </div>
            )}

            {song && (
              <div className="flex-1 min-h-0 flex flex-col justify-end">
                {settings.showWaterfall && (
                  <PianoWaterfall
                    notes={song.notes}
                    transpose={settings.transpose}
                    isPlaying={snapshot.isPlaying}
                    getPlaybackMs={getPlaybackMs}
                    pausedPosition={snapshot.currentMs}
                  />
                )}
                <div className="shrink-0">
                  <PianoKeys
                    activeMidis={combinedMidis}
                    keymap={song.keymap}
                    showKeyLabels={settings.showNoteNames}
                    attachedTop={settings.showWaterfall}
                    onNoteOn={(midi) => void engineClient.pianoNoteOn(midi)}
                    onNoteOff={(midi) => void engineClient.pianoNoteOff(midi)}
                  />
                </div>
              </div>
            )}
          </main>

          {/* Right Docked Panel: Independent Scrollable Measure & Lyrics List */}
          {song && settings.showGuide && (
            <aside
              className="w-[380px] 2xl:w-[430px] shrink-0 h-full min-h-0 border-l p-3.5 flex flex-col gap-2.5"
              style={{
                background: 'var(--md-surface-low)',
                borderColor: 'var(--md-outline-variant)',
              }}
            >
              <div className="flex items-center justify-between shrink-0">
                <div className="flex items-center gap-2">
                  <Keyboard className="w-4 h-4 opacity-70" />
                  <h2 className="text-sm font-bold">{t.measurePanelTitle}</h2>
                  <span
                    className="text-[10px] font-bold px-2 py-0.5 rounded-full"
                    style={{
                      background: 'var(--md-primary-container)',
                      color: 'var(--md-on-primary-container)',
                    }}
                  >
                    RH
                  </span>
                  <span
                    className="text-[10px] font-bold px-2 py-0.5 rounded-full"
                    style={{
                      background: 'var(--md-tertiary-container)',
                      color: 'var(--md-on-tertiary-container)',
                    }}
                  >
                    LH
                  </span>
                </div>
              </div>
              <MeasureGuide
                song={song}
                currentMeasure={snapshot.currentMeasure}
                isPlaying={snapshot.isPlaying}
                showNoteNames={settings.showNoteNames}
                showLyrics={settings.showLyrics}
                measurePrefix={t.measurePrefix}
                onJumpToMs={(ms) => void engineClient.seekMs(ms)}
              />
            </aside>
          )}
        </div>

        {/* Fixed Bottom Transport Bar */}
        <PlayerBar
          isPlaying={snapshot.isPlaying}
          onTogglePlay={() => void engineClient.playToggle().then(applySnapshot)}
          currentMs={snapshot.currentMs}
          totalDurationMs={snapshot.totalDurationMs}
          onSeek={(ms) => engineClient.seekMs(ms).then(applySnapshot).catch((error) => {
            setNotice({ key: 'seekFailed', detail: String(error) });
          })}
          speed={settings.speed}
          onChangeSpeed={(speed) => patchSettings({ speed })}
          transpose={settings.transpose}
          onChangeTranspose={(transpose) => patchSettings({ transpose })}
          volume={settings.volume}
          onChangeVolume={(volume) => patchSettings({ volume })}
          currentMeasure={snapshot.currentMeasure}
          currentChords={currentChords}
          upcomingCue={upcomingCue}
          t={t}
        />
      </div>
    </MotionConfig>
  );
}

export default App;
