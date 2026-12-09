import { useEffect, useMemo, useState } from 'react';
import { AnimatePresence, MotionConfig, motion } from 'framer-motion';
import { Keyboard } from 'lucide-react';
import { pianoEngine } from './audio/pianoEngine';
import { midiOut, type MidiOutputInfo } from './audio/midiOut';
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
import { usePlayback } from './hooks/usePlayback';
import { formatKeyLabel } from './utils/keyFormat';
import { loadSettings, saveSettings } from './utils/settingsStorage';
import type { LayoutMode, PlayMode, SongCatalogItem, SongData } from './types';

export function App() {
  const [initial] = useState(() => loadSettings());

  const [dark, setDark] = useState(initial.dark);
  const [catalog, setCatalog] = useState<SongCatalogItem[]>([]);
  const [selectedSlug, setSelectedSlug] = useState(initial.selectedSlug);
  const [layout, setLayout] = useState<LayoutMode>(initial.layout);
  const [mode, setMode] = useState<PlayMode>(initial.mode);
  const [song, setSong] = useState<SongData | null>(null);

  const [audioReady, setAudioReady] = useState(false);
  const [midiOutputs, setMidiOutputs] = useState<MidiOutputInfo[]>([]);
  const [selectedMidiId, setSelectedMidiId] = useState<string>(initial.selectedMidiId);
  const [volume, setVolume] = useState(initial.volume);
  const [transpose, setTranspose] = useState(initial.transpose);
  const [speed, setSpeed] = useState(initial.speed);
  const [showNoteNames, setShowNoteNames] = useState(initial.showNoteNames);
  const [alwaysSustain, setAlwaysSustain] = useState(initial.alwaysSustain);
  const [showWaterfall, setShowWaterfall] = useState(initial.showWaterfall);
  const [showLyrics, setShowLyrics] = useState(initial.showLyrics);
  const [showGuide, setShowGuide] = useState(initial.showGuide);
  const [showDebug, setShowDebug] = useState(false);
  const [showSettings, setShowSettings] = useState(false);

  useEffect(() => {
    saveSettings({
      dark,
      selectedSlug,
      layout,
      mode,
      showNoteNames,
      alwaysSustain,
      showWaterfall,
      showLyrics,
      showGuide,
      volume,
      speed,
      transpose,
      selectedMidiId,
    });
  }, [
    dark,
    selectedSlug,
    layout,
    mode,
    showNoteNames,
    alwaysSustain,
    showWaterfall,
    showLyrics,
    showGuide,
    volume,
    speed,
    transpose,
    selectedMidiId,
  ]);

  useEffect(() => {
    document.documentElement.classList.toggle('dark', dark);
  }, [dark]);

  useEffect(() => {
    pianoEngine.setVolume(initial.volume);
    void pianoEngine.ensureReady(setAudioReady);
    void midiOut.refresh().then((outputs) => {
      if (initial.selectedMidiId !== 'web' && outputs.some((o) => o.id === initial.selectedMidiId)) {
        midiOut.selectOutput(initial.selectedMidiId);
        midiOut.setSustain(initial.alwaysSustain);
        midiOut.setVolume(initial.volume);
      }
    });
    const unsub = midiOut.subscribe(setMidiOutputs);
    fetch('data/songs.json')
      .then((r) => r.json())
      .then((list: SongCatalogItem[]) => setCatalog(list))
      .catch(() => {});
    return unsub;
  }, [initial]);

  const handleSelectMidiOutput = (val: string) => {
    if (val === '__refresh__') {
      void midiOut.refresh();
      return;
    }
    setSelectedMidiId(val);
    if (val === 'web') {
      midiOut.selectOutput(null);
    } else {
      midiOut.selectOutput(val);
      midiOut.setSustain(alwaysSustain);
      midiOut.setVolume(volume);
    }
  };

  const {
    isPlaying,
    currentMs,
    totalDurationMs,
    autoCodes,
    autoMidis,
    getPlaybackMs,
    togglePlay,
    stopPlayback,
    jumpToMs,
  } = usePlayback({ song, speed, transpose, autoSustain: alwaysSustain, onAudioReady: setAudioReady });

  const {
    sustain,
    userCodes,
    userMidis,
    handlePressPcKey,
    handleReleasePcKey,
    handleMouseNoteOn,
    handleMouseNoteOff,
  } = useKeyboardInput({ song, transpose, alwaysSustain, onAudioReady: setAudioReady });

  useEffect(() => {
    const file = `data/${selectedSlug}_${layout}_${mode}.json`;
    stopPlayback();
    fetch(file)
      .then((r) => r.json())
      .then((data: SongData) => setSong(data))
      .catch(() => {});
  }, [selectedSlug, layout, mode, stopPlayback]);

  const combinedCodes = useMemo(() => {
    const set = new Set(userCodes);
    for (const c of autoCodes) set.add(c);
    return set;
  }, [userCodes, autoCodes]);

  const combinedMidis = useMemo(() => {
    const map = new Map<number, 'rh' | 'lh' | 'user'>();
    for (const [m, hand] of autoMidis.entries()) map.set(m, hand);
    for (const m of userMidis) map.set(m, 'user');
    return map;
  }, [autoMidis, userMidis]);

  const { currentMeasure, upcomingCue } = useMemo(() => {
    if (!song || song.notes.length === 0) return { currentMeasure: 1, upcomingCue: [] as string[] };
    let m = song.notes[0].measure;
    const cues: string[] = [];
    for (const n of song.notes) {
      if (n.tOn <= currentMs + 40) m = n.measure;
      if (n.tOn >= currentMs && n.tOn <= currentMs + 900 && cues.length < 6) {
        cues.push(formatKeyLabel(n.keyLabel));
      }
    }
    return { currentMeasure: m, upcomingCue: cues };
  }, [song, currentMs]);

  const currentChords = song?.measureChords[String(currentMeasure)] ?? [];
  const currentLyric = song?.measureLyrics[String(currentMeasure)] ?? '';

  return (
    <MotionConfig reducedMotion="user">
      <div className="min-h-screen px-4 py-4 md:px-6 max-w-[1760px] mx-auto flex flex-col gap-4">
        <HeaderBar
          audioReady={audioReady}
          midiOutputs={midiOutputs}
          selectedMidiId={selectedMidiId}
          onSelectMidiOutput={handleSelectMidiOutput}
          catalog={catalog}
          selectedSlug={selectedSlug}
          onSelectSlug={setSelectedSlug}
          onOpenSettings={() => setShowSettings(true)}
          dark={dark}
          onToggleDark={() => setDark((d) => !d)}
        />

        <SettingsModal
          open={showSettings}
          onClose={() => setShowSettings(false)}
          layout={layout}
          onChangeLayout={setLayout}
          mode={mode}
          onChangeMode={setMode}
          showNoteNames={showNoteNames}
          onToggleNoteNames={() => setShowNoteNames((v) => !v)}
          alwaysSustain={alwaysSustain}
          onToggleSustain={() => setAlwaysSustain((v) => !v)}
          showWaterfall={showWaterfall}
          onToggleWaterfall={() => setShowWaterfall((v) => !v)}
          showLyrics={showLyrics}
          onToggleLyrics={() => setShowLyrics((v) => !v)}
          showDebug={showDebug}
          onToggleDebug={() => setShowDebug((v) => !v)}
        />

        <AnimatePresence>
          {showDebug && <DebugPanel onClose={() => setShowDebug(false)} />}
        </AnimatePresence>

        {/* Responsive 2-column workspace on large screens */}
        <div
          className={`grid grid-cols-1 gap-4 items-start ${
            showGuide ? 'xl:grid-cols-[minmax(0,1fr)_420px] 2xl:grid-cols-[minmax(0,1fr)_480px]' : ''
          }`}
        >
          {/* Left Main Stage: Player + Lyrics + PC Keyboard + Piano */}
          <div className="flex flex-col gap-4 min-w-0">
            <PlayerBar
              isPlaying={isPlaying}
              onTogglePlay={togglePlay}
              currentMs={currentMs}
              totalDurationMs={totalDurationMs}
              onSeek={(ms) => void jumpToMs(ms)}
              speed={speed}
              onChangeSpeed={setSpeed}
              transpose={transpose}
              onChangeTranspose={setTranspose}
              volume={volume}
              onChangeVolume={(v) => {
                setVolume(v);
                pianoEngine.setVolume(v);
              }}
              currentMeasure={currentMeasure}
              currentChords={currentChords}
              upcomingCue={upcomingCue}
            />

            {showLyrics && <LyricBanner lyric={currentLyric} />}

            {song && (
              <PcKeyboard
                layout={layout}
                keymap={song.keymap}
                activeCodes={combinedCodes}
                sustain={sustain}
                showNoteNames={showNoteNames}
                onPressKey={handlePressPcKey}
                onReleaseKey={handleReleasePcKey}
              />
            )}

            {song && (
              <div className="flex flex-col">
                {showWaterfall && (
                  <PianoWaterfall
                    notes={song.notes}
                    transpose={transpose}
                    isPlaying={isPlaying}
                    getPlaybackMs={getPlaybackMs}
                  />
                )}
                <PianoKeys
                  activeMidis={combinedMidis}
                  keymap={song.keymap}
                  showKeyLabels={showNoteNames}
                  attachedTop={showWaterfall}
                  onNoteOn={handleMouseNoteOn}
                  onNoteOff={handleMouseNoteOff}
                />
              </div>
            )}
          </div>

          {/* Right Sidebar (on xl+): Live Measure & Lyrics Panel */}
          {song && (
            <aside
              className="rounded-3xl p-4 border flex flex-col gap-3 xl:sticky xl:top-4 xl:max-h-[calc(100vh-110px)]"
              style={{
                background: 'var(--md-surface-low)',
                borderColor: 'var(--md-outline-variant)',
              }}
            >
              <div className="flex items-center justify-between shrink-0">
                <div className="flex items-center gap-2">
                  <Keyboard className="w-4 h-4 opacity-70" />
                  <h2 className="text-sm font-bold">Ô nhịp & Lời bài hát</h2>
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
                <button
                  type="button"
                  onClick={() => setShowGuide((v) => !v)}
                  className="px-3 py-1 rounded-full text-xs font-semibold border cursor-pointer"
                  style={{
                    background: 'var(--md-surface)',
                    borderColor: 'var(--md-outline-variant)',
                  }}
                >
                  {showGuide ? 'Thu gọn' : 'Mở rộng'}
                </button>
              </div>
              <AnimatePresence initial={false}>
                {showGuide && (
                  <motion.div
                    initial={{ opacity: 0 }}
                    animate={{ opacity: 1 }}
                    exit={{ opacity: 0 }}
                    transition={{ duration: 0.15 }}
                    className="flex flex-col flex-1 min-h-0"
                  >
                    <MeasureGuide
                      song={song}
                      currentMeasure={currentMeasure}
                      isPlaying={isPlaying}
                      showNoteNames={showNoteNames}
                      showLyrics={showLyrics}
                      onJumpToMs={jumpToMs}
                    />
                  </motion.div>
                )}
              </AnimatePresence>
            </aside>
          )}
        </div>
      </div>
    </MotionConfig>
  );
}

export default App;
