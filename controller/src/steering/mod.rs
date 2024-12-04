mod message;
mod subscription;

pub use message::SteeringMessage;
pub use subscription::steering_subscriber;

use std::default;
use tokio::time::Instant;
use crate::localisation::location::Location;
use crate::steering::SteeringMessage;

// TODO: Move these to the constants file
const ACCEL_CONSTANT_A: f64 = 1.0;
const ACCEL_CONSTANT_B: f64 = 1.0;
const LENGTH_BETWEEN_AXIS: f64 = 34.0;
const ERROR_CONSTANT_A: f64 = 1.0;
const ERROR_CONSTANT_B: f64 = 1.0;
const CAR_SPEED_TO_CM_PER_SECOND_RATIO: f64 = 1.0;

struct CarModel {
    x: f64,
    y: f64,
    voltage: f64,
    last_update_ran: Instant,
    last_localisation_accepted: Instant,
    last_speed_sent: f64,
    speed: f64,
    steering_angle: f64,
    driving_angle: f64,
}

impl CarModel {
    pub fn new() -> Self {
        Self {

        }
    }

    pub fn update(&mut self, new_location: Location){

        let instant_now = Instant::now();
        let last_update_ran_time_passed = instant_now - self.last_update_ran;
        let last_localisation_accepted_time_passed = instant_now - self.last_localisation_accepted;

        self.last_update_ran = instant_now;

        let acceleration = ACCEL_CONSTANT_A + ACCEL_CONSTANT_B * self.voltage.powi(2);
        let target_speed = (150.0 - self.last_speed_sent) * CAR_SPEED_TO_CM_PER_SECOND_RATIO;

        if (self.speed >= target_speed && target_speed > 0) || (self.speed <= target_speed && target_speed < 0) {
            let mut average_speed = target_speed;
            let mut end_speed = target_speed;
        }
        else if (target_speed < 0) {
            end_speed = self.speed - acceleration * last_update_ran_time_passed;
            average_speed = (end_speed + self.speed)/2;
        }
        else {
            end_speed = self.speed + acceleration * last_update_ran_time_passed;
        }

        self.speed = end_speed;

        let old_x = self.x.clone();
        let old_y = self.y.clone();

        if new_location.error >= (ERROR_CONSTANT_A + ERROR_CONSTANT_B * last_localisation_accepted_time_passed) {
            if (steering_angle == 0) {
                let mut net_distance = average_speed * last_update_ran_time_passed;
                let mut radians = 0.0;
            } 
            else {
                let mut radius = LENGTH_BETWEEN_AXIS / steering_angle.sin();
                radians = (average_speed * steering_angle.sin() / LENGTH_BETWEEN_AXIS) * last_update_ran_time_passed;

                let mut net_distance_x = radius * radians.cos() - radius;
                let mut net_distance_y = radius * radians.sin();

                net_distance = (net_distance_x**2 + net_distance_y**2)**0.5;
            }
    
        self.driving_angle = self.driving_angle + radians;

        self.x = self.x + net_distance * cos(self.driving_angle);
        self.y = self.y + net_distance * sin(self.driving_angle);
        }

        else {
            self.last_localisation_accepted = instant_now;
            self.x = //TODO;
            self.y = 1//TODO; 
        }

    }

    

}

