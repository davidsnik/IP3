pub use message::SteeringMessage;
pub use subscription::steering_subscriber;

use std::default;
use std::intrinsics::raw_eq;
use libm::acos;
use tokio::time::Instant;
use crate::localisation::location::Location;
use crate::steering::SteeringMessage;
use crate::gui::mode::Mode::target_coords;
use crate::localisation::location::Location;


// TODO: Move these to the constants file
const ACCEL_CONSTANT_A: f64 = 1.0;
const ACCEL_CONSTANT_B: f64 = 1.0;
const LENGTH_BETWEEN_AXIS: f64 = 34.0;
const ERROR_CONSTANT_A: f64 = 0.01;
const ERROR_CONSTANT_B: f64 = 0.001;
const CAR_SPEED_TO_CM_PER_SECOND_RATIO: f64 = 1.0;
const AGRESSIVE: f64 = 1.0;
const BREAKING: f64 = 0.02;
const STARTING_VOLTAGE: f64 = 18.1;

pub struct CarModel {
    x: f64,
    y: f64,
    voltage: f64,
    last_update_ran: Instant,
    last_localisation_accepted: Instant,
    last_speed_sent: f64,
    speed: f64,
    steering_angle: f64,
    driving_angle: f64,
    last_received_location: Location,
}

impl CarModel {
    pub fn from_location(start_location: Location) -> Self {
        Self {
            x: start_location.position.0,
            y: start_location.position.1,
            voltage: STARTING_VOLTAGE,
            last_update_ran: Instant::now(),
            last_localisation_accepted: Instant::now(),
            last_speed_sent: 0.0,
            speed: 0.0,
            steering_angle: 0.0,
            driving_angle: 0.0,
            last_received_location: start_location,
        }
    }

    pub fn new_location_received(&mut self, location: Location) {
        self.last_localisation_accepted = location;
    }

    pub fn update(&mut self){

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
                let mut radius = LENGTH_BETWEEN_AXIS / self.steering_angle.sin();
                radians = (average_speed * self.steering_angle.sin() / LENGTH_BETWEEN_AXIS) * last_update_ran_time_passed;

                let mut net_distance_x = radius * radians.cos() - radius;
                let mut net_distance_y = radius * radians.sin();

                net_distance = (net_distance_x.pow(2.0) + net_distance_y.pow(2.0)).pow(0.5);
            }
    
        self.driving_angle = self.driving_angle + radians;

        self.x = self.x + net_distance * cos(self.driving_angle);
        self.y = self.y + net_distance * sin(self.driving_angle);
        }

        else {
            self.last_localisation_accepted = instant_now;

            if self.steering_angle < (5 * (f64::consts::PI/180)){
                let mut unit_car = [Location.position.0 - self.x,Location.position.1 - self.y];
                let car_distance = (unit_car[0].pow(2.0) + unit_car[1].pow(2.0)).pow(0.5);
                unit_car = unit_car/car_distance;

                self.driving_angle = acos(unit_car[1]);
            }

            self.x = Location.position.0;
            self.y = Location.position.1;

        }

    }

    pub fn driving(&mut self, new_location: Location) {
        let mut unit_car = [0.0,0.0];
        let mut dot_product = 0.0;
        let mut net_angle = 0.0;
        let mut speed_distance = 0.0;
        let mut car_to_object = [0.0,0.0];
        let mut distance_to_object = 0.0;
        let mut raw_speed = 0.0;

        unit_car[0] = cos(self.driving_angle);
        unit_car[1] = sin(self.driving_angle);

        car_to_object[0] = target_coords[0] - self.x;
        car_to_object[1] = target_coords[1] - self.y;

        distance_to_object = (car_to_object[0].pow(2) + car_to_object[1].pow(2)).pow(0.5);

        let car_to_object_unit = car_to_object/distance_to_object;

        dot_product = car_to_object[0]*unit_car[0] + car_to_object[1]*unit_car[1];

        net_angle = acos(dot_product);

        self.steering_angle = net_angle*AGRESSIVE;


        raw_speed = 150 + (distance_to_object*BREAKING);

        if raw_speed > 165 {
            self.speed = 165;
        }
        else if distance_to_object < 30{
            self.speed = 0;
        }
        else{
            self.speed = raw_speed;
        }


    }

    

}

