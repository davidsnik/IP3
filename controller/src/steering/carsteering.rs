use tokio::time::Instant;

use crate::serial::SerialSenderMessage;

use super::carmodel::CarModelDataFrame;

pub enum CarSteeringMode {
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


pub struct CarSteering {
    steering_mode: CarSteeringMode,

    latest_send_wheel_pwm: Option<u8>,
    latest_send_steering_pwm: Option<u8>,
}

impl CarSteering {
    pub fn new(steering_mode: CarSteeringMode) -> Self {
        Self { 
            steering_mode, 
            latest_send_wheel_pwm: None,
            latest_send_steering_pwm: None,
        }
    }

    pub fn steer(&mut self, latest_frame: Option<CarModelDataFrame>, latest_obstacles: Option<Vec<(f64, f64)>>) -> Option<Vec<SerialSenderMessage>> { // returns none if finished
        // TODO
        None
    }

    pub fn set_wheel_pwm(&mut self, pwm: u8) {
        self.latest_send_wheel_pwm = Some(pwm);
    }

    pub fn set_steering_pwm(&mut self, pwm: u8) {
        self.latest_send_steering_pwm = Some(pwm);
    }
}