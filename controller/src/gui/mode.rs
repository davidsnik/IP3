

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