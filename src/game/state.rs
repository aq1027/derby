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
}
