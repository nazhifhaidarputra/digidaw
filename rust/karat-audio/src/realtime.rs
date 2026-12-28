//! Real-time scheduling for threads that render audio.

use std::{
    thread::sleep,
    time::{Duration, Instant},
};

use audio_thread_priority::{RtPriorityHandle, promote_current_thread_to_real_time};

/// Longest a real-time thread runs before [`RealtimeSlice`] makes it block.
pub const REALTIME_SLICE: Duration = Duration::from_millis(10);

/// Promotes the calling thread to real-time scheduling for audio work. Best effort: the
/// failure is logged, since it only costs headroom. Not real-time safe; call at thread start.
///
/// On Linux the buffer length becomes the process's `RLIMIT_RTTIME`: how long a real-time
/// thread may run without blocking before the kernel kills the process with `SIGXCPU`. The
/// audio thread renders several blocks back to back to fill the output queue, so a second of
/// frames is requested, which RtKit caps at its own maximum, and every real-time thread blocks
/// at least once per [`REALTIME_SLICE`] through [`RealtimeSlice`].
pub fn promote_current_thread(block_frames: usize, sample_rate: u32) -> Option<RtPriorityHandle> {
    let frames = if cfg!(target_os = "linux") {
        sample_rate
    } else {
        u32::try_from(block_frames).unwrap_or(u32::MAX)
    };
    match promote_current_thread_to_real_time(frames, sample_rate) {
        Ok(handle) => Some(handle),
        Err(error) => {
            tracing::warn!("the audio thread runs without real-time priority: {error}");
            None
        }
    }
}

/// Keeps a real-time thread from running a whole [`REALTIME_SLICE`] without blocking, because the
/// kernel kills the process once that exceeds `RLIMIT_RTTIME`. Spinning and yielding do not count as
/// blocking; parking or sleeping does.
pub struct RealtimeSlice {
    slice: Duration,
    since: Instant,
}

impl RealtimeSlice {
    pub fn new(slice: Duration) -> Self {
        Self {
            slice,
            since: Instant::now(),
        }
    }

    /// Records that the thread just blocked.
    pub fn blocked(&mut self) {
        self.since = Instant::now();
    }

    /// Sleeps for a moment once the thread has run a whole slice without blocking. Returns
    /// whether it slept.
    pub fn yield_if_due(&mut self) -> bool {
        if self.since.elapsed() < self.slice {
            return false;
        }
        sleep(Duration::from_micros(20));
        self.blocked();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::{Duration, RealtimeSlice, sleep};

    #[test]
    fn a_thread_running_a_whole_slice_sleeps_once() {
        let mut slice = RealtimeSlice::new(Duration::from_millis(2));
        assert!(!slice.yield_if_due());
        sleep(Duration::from_millis(3));
        assert!(slice.yield_if_due());
        assert!(!slice.yield_if_due());
    }
}
