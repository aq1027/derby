#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoundState {
    Loading,
    Title,
    Ready,
    PitchInFlight,
    Result,
    Paused,
    Complete,
    LoadFailure,
}

impl RoundState {
    pub fn can_transition_to(self, next: RoundState) -> bool {
        matches!(
            (self, next),
            (
                RoundState::Loading,
                RoundState::Title | RoundState::LoadFailure
            ) | (RoundState::LoadFailure, RoundState::Loading)
                | (
                    RoundState::Title,
                    RoundState::Ready | RoundState::LoadFailure
                )
                | (
                    RoundState::Ready,
                    RoundState::PitchInFlight | RoundState::Paused | RoundState::Title,
                )
                | (
                    RoundState::PitchInFlight,
                    RoundState::Result | RoundState::Paused | RoundState::Title,
                )
                | (
                    RoundState::Result,
                    RoundState::Ready
                        | RoundState::Complete
                        | RoundState::Paused
                        | RoundState::Title,
                )
                | (RoundState::Complete, RoundState::Ready | RoundState::Title)
                | (
                    RoundState::Paused,
                    RoundState::Ready
                        | RoundState::PitchInFlight
                        | RoundState::Result
                        | RoundState::Title,
                )
        )
    }
}

use super::Feet;
use super::swing::SwingResult;

#[derive(Debug, Clone)]
pub struct Round {
    swing_limit: u32,
    swings_taken: u32,
    home_runs: u32,
    score: u32,
    longest_hit: Feet,
    active_pitch: Option<u64>,
    last_result: Option<SwingResult>,
    state: RoundState,
    paused_from: Option<RoundState>,
}

impl Default for Round {
    fn default() -> Self {
        Self::new()
    }
}

impl Round {
    pub const SWING_LIMIT: u32 = 10;

    pub fn new() -> Self {
        Self {
            swing_limit: Self::SWING_LIMIT,
            swings_taken: 0,
            home_runs: 0,
            score: 0,
            longest_hit: Feet::ZERO,
            active_pitch: None,
            last_result: None,
            state: RoundState::Title,
            paused_from: None,
        }
    }

    pub fn start(&mut self) -> bool {
        if !self.state.can_transition_to(RoundState::Ready) {
            return false;
        }

        self.reset_values();
        self.state = RoundState::Ready;
        true
    }

    pub fn set_active_pitch(&mut self, pitch_id: u64) -> bool {
        if self.active_pitch.is_some()
            || self.swings_taken >= self.swing_limit
            || !matches!(self.state, RoundState::Ready | RoundState::Result)
        {
            return false;
        }

        self.active_pitch = Some(pitch_id);
        self.state = RoundState::PitchInFlight;
        true
    }

    pub fn record_result(&mut self, result: SwingResult) -> bool {
        if self.active_pitch.take().is_none() || self.state != RoundState::PitchInFlight {
            return false;
        }

        self.swings_taken += 1;
        self.home_runs += u32::from(result.is_home_run());
        self.score += result.points();
        if result.distance() > self.longest_hit {
            self.longest_hit = result.distance();
        }
        self.last_result = Some(result);
        self.state = RoundState::Result;
        true
    }

    pub fn pause(&mut self) -> bool {
        if !matches!(
            self.state,
            RoundState::Ready | RoundState::PitchInFlight | RoundState::Result
        ) {
            return false;
        }

        self.paused_from = Some(self.state);
        self.state = RoundState::Paused;
        true
    }

    pub fn resume(&mut self) -> bool {
        let Some(previous_state) = self.paused_from.take() else {
            return false;
        };
        if self.state != RoundState::Paused || !self.state.can_transition_to(previous_state) {
            self.paused_from = Some(previous_state);
            return false;
        }

        self.state = previous_state;
        true
    }

    pub fn advance_after_result(&mut self) -> bool {
        if self.state != RoundState::Result {
            return false;
        }

        self.state = if self.swings_taken == self.swing_limit {
            RoundState::Complete
        } else {
            RoundState::Ready
        };
        true
    }

    /// Restart is a Paused or Complete action; mid-pitch restarts must pause first.
    pub fn restart(&mut self) -> bool {
        if !matches!(self.state, RoundState::Paused | RoundState::Complete) {
            return false;
        }

        self.reset_values();
        self.state = RoundState::Ready;
        true
    }

    pub fn abandon(&mut self) -> bool {
        self.reset_values();
        self.state = RoundState::Title;
        true
    }

    pub fn swing_limit(&self) -> u32 {
        self.swing_limit
    }

    pub fn swings_taken(&self) -> u32 {
        self.swings_taken
    }

    pub fn home_runs(&self) -> u32 {
        self.home_runs
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn longest_hit(&self) -> Feet {
        self.longest_hit
    }

    pub fn active_pitch(&self) -> Option<u64> {
        self.active_pitch
    }

    pub fn last_result(&self) -> Option<&SwingResult> {
        self.last_result.as_ref()
    }

    pub fn state(&self) -> RoundState {
        self.state
    }

    pub fn paused_from(&self) -> Option<RoundState> {
        self.paused_from
    }

    fn reset_values(&mut self) {
        self.swings_taken = 0;
        self.home_runs = 0;
        self.score = 0;
        self.longest_hit = Feet::ZERO;
        self.active_pitch = None;
        self.last_result = None;
        self.paused_from = None;
    }
}

#[cfg(test)]
mod tests {
    use super::RoundState;

    #[test]
    fn accepts_documented_transitions() {
        assert!(RoundState::Loading.can_transition_to(RoundState::Title));
        assert!(RoundState::Title.can_transition_to(RoundState::Ready));
        assert!(RoundState::Ready.can_transition_to(RoundState::PitchInFlight));
        assert!(RoundState::PitchInFlight.can_transition_to(RoundState::Result));
        assert!(RoundState::Result.can_transition_to(RoundState::Ready));
        assert!(RoundState::Result.can_transition_to(RoundState::Complete));
        assert!(RoundState::Complete.can_transition_to(RoundState::Ready));
    }

    #[test]
    fn rejects_skipped_gameplay_transitions() {
        assert!(!RoundState::Title.can_transition_to(RoundState::Complete));
        assert!(!RoundState::PitchInFlight.can_transition_to(RoundState::Complete));
        assert!(!RoundState::Paused.can_transition_to(RoundState::Complete));
    }

    #[test]
    fn pause_and_resume_preserve_active_pitch() {
        let mut round = super::Round::new();
        assert!(round.start());
        assert!(round.set_active_pitch(7));

        assert!(round.pause());
        assert_eq!(round.state(), RoundState::Paused);
        assert_eq!(round.active_pitch(), Some(7));
        assert_eq!(round.paused_from(), Some(RoundState::PitchInFlight));

        assert!(round.resume());
        assert_eq!(round.state(), RoundState::PitchInFlight);
        assert_eq!(round.active_pitch(), Some(7));
    }

    #[test]
    fn restart_and_abandon_reset_round_values() {
        let mut round = super::Round::new();
        round.start();
        round.set_active_pitch(1);
        assert!(round.pause());

        assert!(round.restart());
        assert_eq!(round.state(), RoundState::Ready);
        assert_eq!(round.active_pitch(), None);
        assert_eq!(round.swings_taken(), 0);

        assert!(round.abandon());
        assert_eq!(round.state(), RoundState::Title);
    }

    #[test]
    fn restart_is_rejected_outside_paused_and_complete() {
        let mut round = super::Round::new();
        assert!(!round.restart());
        assert_eq!(round.state(), RoundState::Title);

        round.start();
        assert!(!round.restart());
        round.set_active_pitch(1);
        assert!(!round.restart());
        assert_eq!(round.state(), RoundState::PitchInFlight);
        assert_eq!(round.active_pitch(), Some(1));
    }

    #[test]
    fn result_advances_to_ready_for_the_next_pitch() {
        let mut round = super::Round::new();
        round.start();
        assert!(!round.advance_after_result());
        round.set_active_pitch(1);
        round.record_result(crate::game::swing::SwingResult::resolve(
            1,
            0,
            60,
            45..=75,
            0,
        ));

        assert!(round.advance_after_result());
        assert_eq!(round.state(), RoundState::Ready);
        assert!(round.set_active_pitch(2));
    }
}
