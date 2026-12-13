import { useCallback, useState } from 'react';
import type { I18nStrings } from '../i18n';
import type { ErrorCode } from '../desktop/contracts';

export type Report = (context: keyof I18nStrings, error?: unknown) => void;

const labels: Partial<Record<ErrorCode, keyof I18nStrings>> = {
  NoSong: 'noSong', DeviceUnavailable: 'deviceUnavailable',
  AudioUnavailable: 'audioUnavailable', InvalidScore: 'invalidScore',
};

export function useNotices() {
  const [notice, setNotice] = useState<keyof I18nStrings | null>(null);
  const report = useCallback<Report>((context, error) => {
    const code = (error as { code?: ErrorCode } | null)?.code;
    // Internal details and absolute paths are not display strings.
    if (code !== 'Superseded') setNotice((code && labels[code]) || context);
  }, []);
  return { notice, report, dismiss: () => setNotice(null) };
}
