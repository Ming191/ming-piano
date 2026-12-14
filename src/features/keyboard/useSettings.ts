import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { useMutation } from '@tanstack/react-query';
import { pianoClient } from '../../desktop/client';
import type { AppSettings, SettingsPatch } from '../../desktop/contracts';
import type { Report } from '../../app/notices';

export function useSettings(initial: AppSettings, report: Report) {
  const [settings, setSettings] = useState(initial);
  const [showSettings, setShowSettings] = useState(false);
  const settingsTrigger = useRef<HTMLElement | null>(null);
  const changingModal = useRef(false);
  const save = useMutation({
    scope: { id: 'preferences' },
    mutationFn: pianoClient.updateSettings,
    onSuccess: saved => setSettings(saved),
    onError: error => report('settingsSaveFailed', error),
  });

  const openSettings = async (trigger: HTMLElement) => {
    if (changingModal.current) return;
    changingModal.current = true;
    try {
      await pianoClient.setKeyboardSuspended(true);
      settingsTrigger.current = trigger;
      setShowSettings(true);
    } catch (error) {
      report('settingsOpenFailed', error);
    } finally {
      changingModal.current = false;
    }
  };

  const closeSettings = async () => {
    if (changingModal.current) return;
    changingModal.current = true;
    try {
      await pianoClient.setKeyboardSuspended(false);
      setShowSettings(false);
    } catch (error) {
      // Leave the dialog open so the user can retry resume.
      report('keyboardResumeFailed', error);
    } finally {
      changingModal.current = false;
    }
  };

  useLayoutEffect(() => {
    if (!showSettings) settingsTrigger.current?.focus();
  }, [showSettings]);

  useEffect(() => {
    document.documentElement.classList.toggle('dark', settings.dark);
  }, [settings.dark]);

  return {
    settings, showSettings, openSettings, closeSettings,
    patchSettings: async (patch: SettingsPatch) => {
      // onError reports failures; slider previews settle on either outcome.
      await save.mutateAsync(patch).catch(() => undefined);
    },
  };
}
