import { useRef, useState } from 'react';
import { useMutation } from '@tanstack/react-query';
import { pianoClient } from '../../desktop/client';
import type { BootstrapPayload, ImportSongResponse, LayoutMode, PlayMode } from '../../desktop/contracts';
import type { Report } from '../../app/notices';

export function useLibrary(boot: BootstrapPayload, report: Report) {
  const [catalog, setCatalog] = useState(boot.catalog);
  const [active, setActive] = useState({
    song: boot.song, selectedSlug: boot.settings.selectedSlug,
    layout: boot.settings.layout, mode: boot.settings.mode,
  });
  // An import may add a catalog entry without changing the active song.
  const versions = useRef({ catalog: boot.snapshot.seq, selection: boot.snapshot.seq });
  const select = useMutation({
    scope: { id: 'song-selection' },
    mutationFn: ({ slug, layout, mode }: { slug: string; layout: LayoutMode; mode: PlayMode }) =>
      pianoClient.selectSong(slug, layout, mode),
    onSuccess: ({ seq, song }, { slug }) => {
      if (seq <= versions.current.selection) return;
      versions.current.selection = seq;
      setActive({ song, selectedSlug: slug, layout: song.layout, mode: song.mode });
    },
    onError: error => report('songLoadFailed', error),
  });
  function accept(result: ImportSongResponse | null) {
    if (!result) return;
    const { seq, song, selected, slug } = result;
    if (seq > versions.current.catalog) {
      versions.current.catalog = seq;
      setCatalog(result.catalog);
    }
    if (!selected || seq <= versions.current.selection) return;
    versions.current.selection = seq;
    setActive(prev => ({
      song, selectedSlug: slug ?? '', layout: song?.layout ?? prev.layout, mode: song?.mode ?? prev.mode,
    }));
  }
  const add = useMutation({
    scope: { id: 'import' },
    mutationFn: pianoClient.importSongDialog, onSuccess: accept,
    onError: error => report('importFailed', error),
  });
  const remove = useMutation({
    mutationFn: pianoClient.deleteSong, onSuccess: accept,
    onError: error => report('deleteFailed', error),
  });
  return {
    ...active, catalog, pending: select.isPending || add.isPending || remove.isPending,
    selectSong: (slug: string, layout: LayoutMode, mode: PlayMode) => select.mutate({ slug, layout, mode }),
    importSong: () => add.mutate(), deleteSong: remove.mutate,
  };
}
