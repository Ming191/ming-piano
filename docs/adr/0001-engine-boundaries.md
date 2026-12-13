# 0001: One note ledger and an ordered desktop engine

**Decision.** Keep a single Rust crate. The domain owns the score index, playback clock, keyboard rules and held-note ledger. Application use cases own serialization and publish effects through ports. Bootstrap wires SQLite, Tauri events, desktop commands, native input, import and sound adapters. Data shared across layers lives in `src-tauri/src/types.rs`; the desktop contract lives in `src/desktop/contracts.ts`.

## State and ordering

- Playback occurrences, independent pointer IDs and physical/UI keys have distinct tokens. A new owner may retrigger; an existing token cannot. Release uses the resolved pitch stored at press. Only the last owner produces NoteOff. Sustain controls synth decay, not ownership. A repeated NoteOn does not promise per-voice isolation on third-party MIDI devices.
- The transport advances using monotonic durations. Expires precede simultaneous starts; ended notes are skipped on catch-up. Seek and resume restart still-sounding notes using the prefix-max end index. Tied segments share the held pitch and end; score order breaks equal-time ties. Stop and song changes retain live input. Focus loss and settings release input only.
- A short state mutation enqueues ordered effects and snapshots. A single worker performs backend writes and desktop publication. React subscribes before bootstrap and rejects stale sequence numbers. Rendering may interpolate, but never schedules audio. TanStack Query handles device cache and mutations; it does not own the playback clock.
- Import parsing and variant construction run outside the state and repository locks. A dedicated import gate serializes slug allocation. The repository serializes only storage work and ordered publication. A selection generation captured before the file dialog protects later selections. Song, variants and any resulting preference change commit atomically. Deleting the active song clears the selection. Old settings are normalized once in storage, not interpreted at every playback or render.
- MusicXML grace ornaments consume no beats and are not played. Tempo changes affect event timing; the displayed MusicXML BPM remains the final tempo, MIDI BPM is the first encountered tempo, and SMPTE durations use physical ticks.

## Output lifecycle

Device requests receive tickets before blocking work. An unavailable output remains unselected; a rejected switch leaves the old device active. Changes restore volume, sustain and one held note per pitch on the new backend. Persistence failure after activation is reported separately. MIDI IDs use the device identifier supplied by midir rather than a mutable port index. A saved index must be reselected.

The blocking command worker constructs a SoundFont synthesizer. The CPAL callback swaps prepared objects at a block boundary and returns the old object through a one-slot retirement queue. Only acknowledged swaps update state. Timeouts cancel unclaimed work. Note traffic uses an independent 1,024-slot queue; overflow requests a reset, marks the stream failed and requires explicit reselection. Rendering uses fixed 2,048-frame scratch buffers in chunks. Crossbeam channels were already in the native dependency graph; direct use avoids implementing a queue or waiting in the callback. The x86 bridge has a separate dependency graph.

Pianissimo must acknowledge READY within five seconds. A bounded writer isolates its pipe from dispatch; disconnects or overload make the output unavailable. Shutdown asks the child to exit, then kills and reaps that child if necessary. OS/hardware latency, external plug-in behavior, and actual hotplug require manual verification.

## Known limits

The ordered application queue is not a hard-real-time bus: a slow driver or desktop event sink can delay later batches. The real-time callback uses only nonblocking queue operations. SQLite is serialized by a repository mutex, not an asynchronous connection pool. Benchmarks report software-only times, not guarantees or cross-machine comparisons.
