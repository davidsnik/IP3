use std::fmt::Display;





#[derive(Debug, Clone)]
pub enum Mode {
    Inactive,
    Manual,
    WallTest,
    PulseRecording,
    Localisation,
    ChallengeA {
        target_coords: (f64, f64)
    },
}

impl Default for Mode {
    fn default() -> Self {
        Mode::Inactive
    }
}

impl Display for Mode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Mode::Inactive => write!(f, "{}", "Inactive"),
            Mode::Manual => write!(f, "{}", "Manual"),
            Mode::WallTest => write!(f, "{}", "Wall Test"),
            Mode::PulseRecording => write!(f, "{}", "Pulse Recording"),
            Mode::Localisation => write!(f, "{}", "Localisation"),
            Mode::ChallengeA { target_coords } => write!(f, "Challenge A ({:.3},{:.3})", target_coords.0, target_coords.1),
        }
    }
}