use tokio::time::Instant;
use crate::constants::STEERING_CAR_MODEL_BUFFER_LEN;
use crate::localisation::location::Location;
use crate::gui::Mode;


#[derive(Default, Debug, Clone)]
pub struct CarModelDataFrame {
    pub position: Option<(f64, f64)>, // m m
    pub orientation: Option<f64>, // rad
    pub speed: Option<f64>, // m/s
}


#[derive(Default, Debug, Clone)]
pub struct CarModel {
    pub latest_calculated_model_data_frames: Vec<(CarModelDataFrame, Instant)>,

    latest_received_positions: Vec<((f64, f64), Instant)>,
    latest_received_voltages: Vec<(f32, Instant)>,

    latest_send_wheel_pwms: Vec<(u8, Instant)>,
    latest_send_steering_pwms: Vec<(u8, Instant)>
}


impl CarModel {
    pub fn update(&mut self) {
        // TODO
    }

    pub fn get_latest_frame(&self) -> Option<CarModelDataFrame> {
        let len = self.latest_calculated_model_data_frames.len();
        if len != 0 {
            Some(self.latest_calculated_model_data_frames[len-1].0.clone())
        } else {
            None
        }
    }

    pub fn set_position(&mut self, position: (f64, f64)) {
        let timestamped = (position, Instant::now());
        if self.latest_received_positions.len() != STEERING_CAR_MODEL_BUFFER_LEN {
            self.latest_received_positions.push(timestamped);
        } else {
            self.latest_received_positions.rotate_left(1);
            self.latest_received_positions[STEERING_CAR_MODEL_BUFFER_LEN-1] = timestamped;
        }
    }
    pub fn set_voltage(&mut self, voltage: f32) {
        let timestamped = (voltage, Instant::now());
        if self.latest_received_voltages.len() != STEERING_CAR_MODEL_BUFFER_LEN {
            self.latest_received_voltages.push(timestamped);
        } else {
            self.latest_received_voltages.rotate_left(1);
            self.latest_received_voltages[STEERING_CAR_MODEL_BUFFER_LEN-1] = timestamped;
        }
    }
    pub fn set_wheel_pwm(&mut self, pwm: u8) {
        let timestamped = (pwm, Instant::now());
        if self.latest_send_wheel_pwms.len() != STEERING_CAR_MODEL_BUFFER_LEN {
            self.latest_send_wheel_pwms.push(timestamped);
        } else {
            self.latest_send_wheel_pwms.rotate_left(1);
            self.latest_send_wheel_pwms[STEERING_CAR_MODEL_BUFFER_LEN-1] = timestamped;
        }
    }
    pub fn set_steering_pwm(&mut self, pwm: u8) {
        let timestamped = (pwm, Instant::now());
        if self.latest_send_steering_pwms.len() != STEERING_CAR_MODEL_BUFFER_LEN {
            self.latest_send_steering_pwms.push(timestamped);
        } else {
            self.latest_send_steering_pwms.rotate_left(1);
            self.latest_send_steering_pwms[STEERING_CAR_MODEL_BUFFER_LEN-1] = timestamped;
        }
    }
}

/*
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
        self.last_received_location = location;
    }

    pub fn update(&mut self){

        let instant_now = Instant::now();
        let last_update_ran_time_passed = instant_now - self.last_update_ran;
        let last_localisation_accepted_time_passed = instant_now - self.last_localisation_accepted;

        self.last_update_ran = instant_now;

        let acceleration = ACCEL_CONSTANT_A + ACCEL_CONSTANT_B * self.voltage.powi(2);
        let target_speed = (150.0 - self.last_speed_sent) * CAR_SPEED_TO_CM_PER_SECOND_RATIO;

        let mut average_speed = 0.0;
        let mut end_speed = 0.0;
        if (self.speed >= target_speed && target_speed > 0.0) || (self.speed <= target_speed && target_speed < 0.0) {
            average_speed = target_speed;
            end_speed = target_speed;
        }
        else if target_speed < 0.0 {
            end_speed = self.speed - acceleration * ((last_update_ran_time_passed.as_millis() as f64) * 1.0e3);
            average_speed = (end_speed + self.speed)/2.0;
        }
        else {
            end_speed = self.speed + acceleration * ((last_update_ran_time_passed.as_millis() as f64) * 1.0e3);
            average_speed = (end_speed + self.speed)/2.0;
        }

        self.speed = end_speed;

        let old_x = self.x.clone();
        let old_y = self.y.clone();

        let mut net_distance = 0.0;
        let mut radians = 0.0;
        if self.last_received_location.error >= (ERROR_CONSTANT_A + ERROR_CONSTANT_B * ((last_localisation_accepted_time_passed.as_millis() as f64) * 1.0e3)) {
            if self.steering_angle == 0.0 {
                net_distance = average_speed * ((last_localisation_accepted_time_passed.as_millis() as f64) * 1.0e3);
                radians = 0.0;
            } 
            else {
                let mut radius = LENGTH_BETWEEN_AXIS / self.steering_angle.sin();
                radians = (average_speed * self.steering_angle.sin() / LENGTH_BETWEEN_AXIS) * ((last_update_ran_time_passed.as_millis() as f64) * 1.0e3);

                let mut net_distance_x = radius * radians.cos() - radius;
                let mut net_distance_y = radius * radians.sin();

                net_distance = (net_distance_x.powi(2) + net_distance_y.powi(2)).powf(0.5);
            }
    
        self.driving_angle = self.driving_angle + radians;

        self.x = self.x + net_distance * self.driving_angle.cos();
        self.y = self.y + net_distance * self.driving_angle.sin();
        }

        else {
            self.last_localisation_accepted = instant_now;

            if self.steering_angle < (5.0 * (std::f64::consts::PI/180.0)){
                let mut unit_car = [self.last_received_location.position.0 - self.x, self.last_received_location.position.1 - self.y];
                let car_distance = (unit_car[0].powi(2) + unit_car[1].powi(2)).powf(0.5);
                unit_car[0] /= car_distance;
                unit_car[1] /= car_distance;

                self.driving_angle = unit_car[1].acos();
            }

            self.x = self.last_received_location.position.0;
            self.y = self.last_received_location.position.1;

        }

    }

    pub fn driving(&mut self, new_location: Location, target_coords: (f64, f64)) {
        let mut unit_car = [0.0,0.0];
        let mut dot_product = 0.0;
        let mut net_angle = 0.0;
        let mut speed_distance = 0.0;
        let mut car_to_object = [0.0,0.0];
        let mut distance_to_object = 0.0;
        let mut raw_speed = 0.0;

        unit_car[0] = self.driving_angle.cos();
        unit_car[1] = self.driving_angle.sin();

        car_to_object[0] = target_coords.0 - self.x;
        car_to_object[1] = target_coords.1 - self.y;

        distance_to_object = (car_to_object[0].powi(2) + car_to_object[1].powi(2)).powf(0.5);

        car_to_object[0] /= distance_to_object;
        car_to_object[1] /= distance_to_object;

        dot_product = car_to_object[0]*unit_car[0] + car_to_object[1]*unit_car[1];

        net_angle = dot_product.acos();

        self.steering_angle = net_angle*AGRESSIVE;


        raw_speed = 150.0 + (distance_to_object*BREAKING);

        if raw_speed > 165.0 {
            self.speed = 165.0;
        }
        else if distance_to_object < 30.0 {
            self.speed = 0.0;
        }
        else{
            self.speed = raw_speed;
        }


    }

    

}
*/

