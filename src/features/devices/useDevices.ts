import { useMutation, useQuery } from '@tanstack/react-query';
import { pianoClient } from '../../desktop/client';
import type { MidiOutputInfo } from '../../desktop/contracts';
import type { Publish } from '../../desktop/snapshotStore';
import type { Report } from '../../app/notices';

export function useDevices(initial: MidiOutputInfo[], publish: Publish, report: Report) {
  const midi = useQuery({
    queryKey: ['midi-outputs'], queryFn: pianoClient.listMidiOutputs,
    initialData: initial, staleTime: Infinity,
  });
  const select = useMutation({
    scope: { id: 'device-change' },
    mutationFn: pianoClient.selectMidiOutput,
    onSuccess: publish,
    onError: error => report('deviceUnavailable', error),
  });
  const font = useMutation({
    scope: { id: 'device-change' },
    mutationFn: pianoClient.loadSoundfont,
    onSuccess: response => { if (response) publish(response[0]); },
    onError: error => report('soundfontFailed', error),
  });
  return {
    midiOutputs: midi.data,
    pending: select.isPending || font.isPending || midi.isFetching,
    selectOutput(id: string) {
      if (id === '__refresh__') {
        void midi.refetch({ throwOnError: true }).catch(error => report('deviceUnavailable', error));
      } else if (id) select.mutate(id);
    },
    loadSoundfont: font.mutate,
  };
}
