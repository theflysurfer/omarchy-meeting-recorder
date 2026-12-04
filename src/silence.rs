//! Stops a recording nobody stopped: after a long stretch where neither the
//! microphone nor the computer audio carries anything louder than room noise,
//! the meeting is over. A recording left running overnight would otherwise
//! keep going for hours (one ran 12.5 hours after a one-hour call).

/// A peak above this (about -30 dBFS) is someone speaking, on either side.
/// Speech in a call peaks around -20 to -6 dBFS; an empty room after the call
/// stays below -40 dBFS, with rare knocks that do not reach this.
pub const SOUND_LEVEL: f32 = 0.03;

/// How long both tracks must stay quiet before the recording stops.
pub const QUIET_LIMIT_SECS: i64 = 15 * 60;

/// Watches the loudest recent peak of both tracks, tick by tick.
#[derive(Debug, Clone)]
pub struct SilenceWatch {
    /// Recorded seconds at the last tick that carried sound.
    last_sound: i64,
    limit: i64,
}

impl SilenceWatch {
    pub fn new(limit: i64) -> Self {
        Self {
            last_sound: 0,
            limit,
        }
    }

    /// Restarts the count, e.g. when a recording starts or resumes from a pause.
    pub fn reset(&mut self, now: i64) {
        self.last_sound = now;
    }

    /// `now` is the recorded time in seconds (pauses left out), `peak` the
    /// loudest recent peak of both tracks. True once the quiet has lasted
    /// `limit` seconds: the caller stops the recording.
    pub fn heard(&mut self, now: i64, peak: f32) -> bool {
        if peak >= SOUND_LEVEL || now < self.last_sound {
            self.last_sound = now;
        }
        now - self.last_sound >= self.limit
    }
}

/// The notification shown when the recording stopped by itself.
pub fn stop_message(limit: i64) -> String {
    format!("Recording stopped after {} minutes of silence", limit / 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_after_the_limit_of_quiet() {
        let mut w = SilenceWatch::new(QUIET_LIMIT_SECS);
        w.reset(0);
        assert!(!w.heard(10, 0.5));
        assert!(!w.heard(10 + QUIET_LIMIT_SECS - 1, 0.001));
        assert!(w.heard(10 + QUIET_LIMIT_SECS, 0.001));
    }

    #[test]
    fn any_speech_restarts_the_count() {
        let mut w = SilenceWatch::new(60);
        w.reset(0);
        assert!(!w.heard(50, 0.0));
        assert!(!w.heard(55, 0.2)); // someone speaks
        assert!(!w.heard(110, 0.0));
        assert!(w.heard(115, 0.0));
    }

    #[test]
    fn room_noise_below_the_level_does_not_keep_it_going() {
        // The 03/12 meeting: after the call, the mic peaked at about -40 dBFS.
        let mut w = SilenceWatch::new(60);
        w.reset(0);
        let knock = 10f32.powf(-40.0 / 20.0);
        for t in 1..60 {
            assert!(!w.heard(t, knock));
        }
        assert!(w.heard(60, knock));
    }

    #[test]
    fn a_long_meeting_with_speech_never_stops() {
        let mut w = SilenceWatch::new(QUIET_LIMIT_SECS);
        w.reset(0);
        // Five hours, someone speaks every ten minutes.
        for t in 0..5 * 3600 {
            let peak = if t % 600 == 0 { 0.3 } else { 0.0 };
            assert!(!w.heard(t, peak));
        }
    }

    #[test]
    fn a_reset_on_resume_forgets_the_quiet_before_the_pause() {
        let mut w = SilenceWatch::new(60);
        w.reset(0);
        assert!(!w.heard(59, 0.0)); // 59 s of quiet, then a pause
        w.reset(59); // resumed: the recorded clock is still at 59
        assert!(!w.heard(60, 0.0));
        assert!(!w.heard(118, 0.0));
        assert!(w.heard(119, 0.0));
    }

    #[test]
    fn message_says_how_long() {
        assert_eq!(
            stop_message(QUIET_LIMIT_SECS),
            "Recording stopped after 15 minutes of silence"
        );
    }
}
