import { useState } from 'react';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { AnimatePresence, MotionConfig } from 'framer-motion';
import { Keyboard } from 'lucide-react';
import { DebugPanel } from '../components/DebugPanel';
import { HeaderBar } from '../components/HeaderBar';
import { LyricBanner } from '../components/LyricBanner';
import { MeasureGuide } from '../components/MeasureGuide';
import { PcKeyboard } from '../components/PcKeyboard';
import { PianoKeys } from '../components/PianoKeys';
import { PianoWaterfall } from '../components/PianoWaterfall';
import { PlayerBar } from '../components/PlayerBar';
import { SettingsModal } from '../components/SettingsModal';
import { getStrings } from '../i18n';
import { useNotices } from './notices';
import { useDesktop } from './useDesktop';
import { useDevices } from '../features/devices/useDevices';
import { useKeyboardInput } from '../features/keyboard/useKeyboardInput';
import { useSettings } from '../features/keyboard/useSettings';
import { useLibrary } from '../features/library/useLibrary';
import { usePlayer } from '../features/player/usePlayer';
import { useScoreProjection } from '../features/score/useScoreProjection';
import type { BootstrapPayload, EngineSnapshot } from '../desktop/contracts';
import type { Publish } from '../desktop/snapshotStore';

export function App() {
  const notices = useNotices();
  const { boot, snapshot, publish } = useDesktop(notices.report);
  const [queries] = useState(() => new QueryClient({
    defaultOptions: {
      queries: { networkMode: 'always', retry: false, refetchOnWindowFocus: false, refetchOnReconnect: false },
      mutations: { networkMode: 'always', retry: false },
    },
  }));
  if (!boot || !snapshot) {
    return notices.notice ? <div role="alert">{getStrings(navigator.language.startsWith('vi') ? 'vi' : 'en')[notices.notice]}</div> : null;
  }
  return (
    <QueryClientProvider client={queries}>
      <Studio boot={boot} snapshot={snapshot} publish={publish} {...notices} />
    </QueryClientProvider>
  );
}

interface StudioProps extends ReturnType<typeof useNotices> {
  boot: BootstrapPayload;
  snapshot: EngineSnapshot;
  publish: Publish;
}

function Studio({ boot, snapshot, publish, report, notice, dismiss }: StudioProps) {
  const [showDebug, setShowDebug] = useState(false);
  const { settings, patchSettings, showSettings, openSettings, closeSettings } = useSettings(boot.settings, report);
  const library = useLibrary(boot, report);
  const { song } = library;
  const devices = useDevices(boot.midiOutputs, publish, report);
  const player = usePlayer(snapshot, settings.speed, publish, report);
  const { combinedCodes, combinedMidis, upcomingCue, currentChords, currentLyric } = useScoreProjection(song, snapshot, settings.labelMode);
  const keyboard = useKeyboardInput(song?.keymap, showSettings, report);
  const t = getStrings(settings.locale);

  return (
    <MotionConfig reducedMotion="user">
      <div
        aria-busy={library.pending || devices.pending}
        inert={showSettings}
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
          midiOutputs={devices.midiOutputs}
          selectedMidiId={snapshot.selectedMidiId}
          onSelectMidiOutput={devices.selectOutput}
          catalog={library.catalog}
          selectedSlug={library.selectedSlug}
          onSelectSlug={(slug) => library.selectSong(slug, library.layout, library.mode)}
          onImportSong={library.importSong}
          onDeleteSong={library.deleteSong}
          showGuide={settings.showGuide}
          onToggleGuide={() => patchSettings({ showGuide: !settings.showGuide })}
          onOpenSettings={(trigger) => void openSettings(trigger)}
          dark={settings.dark}
          onToggleDark={() => patchSettings({ dark: !settings.dark })}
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
                  layout={library.layout}
                  keymap={song.keymap}
                  activeCodes={combinedCodes}
                  sustain={snapshot.sustain}
                  labelMode={settings.labelMode}
                  onPressKey={keyboard.press}
                  onReleaseKey={keyboard.release}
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
                    getPlaybackMs={player.getPlaybackMs}
                    pausedPosition={snapshot.currentMs}
                  />
                )}
                <div className="shrink-0">
                  <PianoKeys
                    activeMidis={combinedMidis}
                    keymap={song.keymap}
                    labelMode={settings.labelMode}
                    attachedTop={settings.showWaterfall}
                    onNoteOn={keyboard.noteOn}
                    onNoteOff={keyboard.noteOff}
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
                labelMode={settings.labelMode}
                showLyrics={settings.showLyrics}
                measurePrefix={t.measurePrefix}
                onJumpToMs={player.seek}
              />
            </aside>
          )}
        </div>

        {/* Fixed Bottom Transport Bar */}
        <PlayerBar
          isPlaying={snapshot.isPlaying}
          canPlay={!!song && snapshot.totalDurationMs > 0}
          onTogglePlay={player.toggle}
          currentMs={snapshot.currentMs}
          totalDurationMs={snapshot.totalDurationMs}
          onSeek={player.seek}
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
      {notice && (
        <div className="fixed top-14 left-1/2 z-[60] flex w-[min(90vw,44rem)] -translate-x-1/2 items-start gap-3 rounded-xl border px-4 py-3 shadow-lg"
          style={{ background: 'var(--md-surface-low)', color: 'var(--md-on-surface)', borderColor: 'var(--md-outline-variant)' }}>
          <div role="alert" className="min-w-0 flex-1 break-words text-sm">
            {t[notice]}
          </div>
          <button type="button" className="text-sm underline" onClick={dismiss}>{t.close}</button>
        </div>
      )}
      <SettingsModal
        open={showSettings}
        hasSong={!!song}
        onClose={closeSettings}
        locale={settings.locale}
        onChangeLocale={(locale) => patchSettings({ locale })}
        layout={library.layout}
        onChangeLayout={(layout) => library.selectSong(library.selectedSlug, layout, library.mode)}
        mode={library.mode}
        onChangeMode={(mode) => library.selectSong(library.selectedSlug, library.layout, mode)}
        labelMode={settings.labelMode}
        onChangeLabelMode={(labelMode) => patchSettings({ labelMode })}
        alwaysSustain={settings.alwaysSustain}
        onToggleSustain={() => patchSettings({ alwaysSustain: !settings.alwaysSustain })}
        showWaterfall={settings.showWaterfall}
        onToggleWaterfall={() => patchSettings({ showWaterfall: !settings.showWaterfall })}
        showLyrics={settings.showLyrics}
        onToggleLyrics={() => patchSettings({ showLyrics: !settings.showLyrics })}
        showDebug={showDebug}
        onToggleDebug={() => setShowDebug((v) => !v)}
        soundfontPath={snapshot.soundfontPath}
        onLoadSoundfont={devices.loadSoundfont}
        t={t}
      />
    </MotionConfig>
  );
}
