use crate::types::SongData;
use std::{sync::Arc, time::Duration};

/// Stored score times are milliseconds; the transport itself uses monotonic durations.
pub fn millis(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
}

pub fn duration(ms: f64) -> Duration {
    Duration::try_from_secs_f64(ms / 1000.0).unwrap_or_default()
}

pub struct Score {
    pub song: Arc<SongData>,
    end_prefix: Vec<f64>,
}

impl Score {
    pub fn new(mut song: SongData) -> Self {
        song.notes.sort_by(|a, b| a.t_on.total_cmp(&b.t_on));
        let mut end = 0.0_f64;
        let end_prefix = song
            .notes
            .iter()
            .map(|note| {
                end = end.max(note.t_off);
                end
            })
            .collect();
        Self {
            song: Arc::new(song),
            end_prefix,
        }
    }

    pub fn length(&self) -> Duration {
        duration(self.end_prefix.last().copied().unwrap_or_default())
    }

    /// Include sounding notes across the seek point without scanning from bar one.
    pub fn first_candidate(&self, ms: f64) -> usize {
        self.end_prefix.partition_point(|&end| end <= ms)
    }

    pub fn measure_at(&self, ms: f64) -> u32 {
        let notes = &self.song.notes;
        let index = notes.partition_point(|n| n.t_on <= ms);
        notes.get(index.saturating_sub(1)).map_or(1, |n| n.measure)
    }
}
