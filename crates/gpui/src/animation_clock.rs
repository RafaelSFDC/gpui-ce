//! Virtualizable monotonic clock for animations and style transitions.
//!
//! In production builds (without `test` or `test-support`), [`now`] compiles
//! down to an inlined `scheduler::Instant::now()` with zero overhead.
//!
//! In test / `test-support` builds, tests and debug bridges can pause the clock
//! and advance it deterministically to inspect animation frames at `t=0`,
//! `t=mid`, interruption/reversal, and `t=end`.

pub use scheduler::Instant;

/// Returns the current monotonic instant for animations and transitions.
#[cfg(not(any(test, feature = "test-support")))]
#[inline(always)]
pub fn now() -> Instant {
    Instant::now()
}

#[cfg(any(test, feature = "test-support"))]
mod virtual_clock {
    use super::Instant;
    use parking_lot::Mutex;
    use std::time::Duration;

    struct ClockState {
        paused: bool,
        base_real: Instant,
        virtual_elapsed: Duration,
    }

    static CLOCK: Mutex<Option<ClockState>> = Mutex::new(None);

    /// Returns the current monotonic instant (frozen + advanced when paused).
    #[inline]
    pub fn now() -> Instant {
        let guard = CLOCK.lock();
        if let Some(state) = guard.as_ref()
            && state.paused
        {
            return state.base_real + state.virtual_elapsed;
        }
        Instant::now()
    }

    /// Pauses the animation clock at the current instant.
    pub fn pause() {
        let mut guard = CLOCK.lock();
        match guard.as_mut() {
            Some(state) if state.paused => {}
            _ => {
                *guard = Some(ClockState {
                    paused: true,
                    base_real: Instant::now(),
                    virtual_elapsed: Duration::ZERO,
                });
            }
        }
    }

    /// Advances the paused animation clock by `duration`.
    /// If the clock is not paused yet, pauses it first and then advances.
    pub fn advance(duration: Duration) {
        let mut guard = CLOCK.lock();
        let state = guard.get_or_insert_with(|| ClockState {
            paused: true,
            base_real: Instant::now(),
            virtual_elapsed: Duration::ZERO,
        });
        if !state.paused {
            state.paused = true;
            state.base_real = Instant::now();
            state.virtual_elapsed = Duration::ZERO;
        }
        state.virtual_elapsed = state.virtual_elapsed.saturating_add(duration);
    }

    /// Resumes real-time progression for animations.
    pub fn resume() {
        *CLOCK.lock() = None;
    }

    /// Returns whether the virtual animation clock is currently paused.
    pub fn is_paused() -> bool {
        CLOCK.lock().as_ref().is_some_and(|s| s.paused)
    }

    /// Returns total milliseconds advanced since [`pause`].
    pub fn elapsed_virtual_ms() -> u64 {
        CLOCK
            .lock()
            .as_ref()
            .filter(|s| s.paused)
            .map(|s| s.virtual_elapsed.as_millis() as u64)
            .unwrap_or(0)
    }
}

#[cfg(any(test, feature = "test-support"))]
pub use virtual_clock::{advance, elapsed_virtual_ms, is_paused, now, pause, resume};
