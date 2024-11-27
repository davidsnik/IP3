#[derive(Clone, Debug)]
pub struct Location {
    pub position: (f64, f64), // meters
    pub error: f64, // Float that indicates how much error there is in the estimation. Lower is better
                    // An error larger than 1.0 means the estimate is terrible
}

impl Location {
    pub fn from_x_y_and_error(x: f64, y: f64, error: f64) -> Self {
        Self {
            position: (x, y),
            error,
        }
    }
}