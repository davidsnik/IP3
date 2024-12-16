use std::fmt::Display;





#[derive(Debug, Clone)]
pub enum Mode {
    Inactive,
    Manual,
    WallTest,
    PulseRecording,
    Localisation,
    ChallengeA { // navigate from start to point A
        target_coords: (f64, f64)
    },
    ChallengeB { // navigate from start to point A to point B
        target_coords_a: (f64, f64),
        target_coords_b: (f64, f64)
    },
    ChallengeC { // navigate from start to point A avoiding obstacles
        target_coords: (f64, f64)
    },
    ChallengeD { // navigate from start to point A avoiding car with active beacon
        target_coords: (f64, f64)
    },
    FreeChallenge { // navigate to each point in the vector in order avoiding car with active beacon and obstacles
        target_coords: Vec<(f64, f64)>
    }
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
            Mode::ChallengeB { target_coords_a, target_coords_b } => write!(f, "Challenge B ({:.3},{:.3}) ({:.3},{:.3})", target_coords_a.0, target_coords_a.1, target_coords_b.0, target_coords_b.1),
            Mode::ChallengeC { target_coords } => write!(f, "Challenge C ({:.3},{:.3})", target_coords.0, target_coords.1),
            Mode::ChallengeD { target_coords } => write!(f, "Challenge D ({:.3},{:.3})", target_coords.0, target_coords.1),
            Mode::FreeChallenge { target_coords } => write!(f, "Free Challenge {}", &target_coords.iter().fold(String::new(), |s, c| {s + &format!("({:.3}, {:.3}) ", c.0, c.1)})),
        }
    }
}