use tokio::time::Instant;

use crate::{constants::STEERING_CAR_STEERING_BUFFER_LEN, serial::SerialSenderMessage};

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

    latest_received_ultrasone_right: Vec<(u16, Instant)>,
    latest_received_ultrasone_left: Vec<(u16, Instant)>,

    latest_send_wheel_pwms: Vec<(u8, Instant)>,
    latest_send_steering_pwms: Vec<(u8, Instant)>,
}

impl CarSteering {
    pub fn new(steering_mode: CarSteeringMode) -> Self {
        Self { 
            steering_mode, 
            latest_received_ultrasone_right: Vec::new(), 
            latest_received_ultrasone_left: Vec::new(),
            latest_send_wheel_pwms: Vec::new(),
            latest_send_steering_pwms: Vec::new(),
        }
    }

    pub fn steer(&mut self, latest_model_frames: &Vec<(CarModelDataFrame, Instant)>) -> Option<Vec<SerialSenderMessage>> { // returns none if finished
        // TODO
        None
    }

    pub fn set_ultrasone_right(&mut self, dist: u16) {
        let timestamped = (dist, Instant::now());
        if self.latest_received_ultrasone_right.len() != STEERING_CAR_STEERING_BUFFER_LEN {
            self.latest_received_ultrasone_right.push(timestamped);
        } else {
            self.latest_received_ultrasone_right.rotate_left(1);
            self.latest_received_ultrasone_right[STEERING_CAR_STEERING_BUFFER_LEN-1] = timestamped;
        }
    }

    pub fn set_ultrasone_left(&mut self, dist: u16) {
        let timestamped = (dist, Instant::now());
        if self.latest_received_ultrasone_left.len() != STEERING_CAR_STEERING_BUFFER_LEN {
            self.latest_received_ultrasone_left.push(timestamped);
        } else {
            self.latest_received_ultrasone_left.rotate_left(1);
            self.latest_received_ultrasone_left[STEERING_CAR_STEERING_BUFFER_LEN-1] = timestamped;
        }
    }

    pub fn set_wheel_pwm(&mut self, pwm: u8) {
        let timestamped = (pwm, Instant::now());
        if self.latest_send_wheel_pwms.len() != STEERING_CAR_STEERING_BUFFER_LEN {
            self.latest_send_wheel_pwms.push(timestamped);
        } else {
            self.latest_send_wheel_pwms.rotate_left(1);
            self.latest_send_wheel_pwms[STEERING_CAR_STEERING_BUFFER_LEN-1] = timestamped;
        }
    }

    pub fn set_steering_pwm(&mut self, pwm: u8) {
        let timestamped = (pwm, Instant::now());
        if self.latest_send_steering_pwms.len() != STEERING_CAR_STEERING_BUFFER_LEN {
            self.latest_send_steering_pwms.push(timestamped);
        } else {
            self.latest_send_steering_pwms.rotate_left(1);
            self.latest_send_steering_pwms[STEERING_CAR_STEERING_BUFFER_LEN-1] = timestamped;
        }
    }
}