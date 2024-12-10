use std::fmt::Display;





#[derive(Debug, Clone)]
pub enum Mode {
    Inactive,
    Manual,
    WallTest,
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
        write!(f, "Mode: {}", match self {
            Mode::Inactive => "Inactive".to_string(),
            Mode::Manual => "Manual".to_string(),
            Mode::WallTest => "Wall Test".to_string(),
            Mode::Localisation => "Localisation".to_string(),
            Mode::ChallengeA { target_coords } => format!("Challenge A ({:.3},{:.3})", target_coords.0, target_coords.1),
        })
    }
}