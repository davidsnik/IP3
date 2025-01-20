use iced::Radians;
use tokio::time::Instant;
use crate::constants::{ACCEL_CONSTANT_A, ACCEL_CONSTANT_B, CAR_MODEL_MIN_LOCALISATION_DIST, CAR_SPEED_TO_M_PER_SECOND_RATIO, ERROR_CONSTANT_A, ERROR_CONSTANT_B, LENGTH_BETWEEN_AXIS, STEERING_ANGLE_THRESHOLD, STEERING_CAR_MODEL_BUFFER_LEN};
use crate::localisation::location::Location;
use crate::gui::Mode;


#[derive(Default, Debug, Clone)]
pub struct CarModelDataFrame {
    pub position: (f64, f64), // m m
    pub orientation: f64, // rad
    pub speed: f64, // m/s
}

impl CarModelDataFrame {
    pub fn empty() -> Self{
        Self {
            position: (0.0, 0.0),
            orientation: 0.0,
            speed: 0.0,
        }
    }
}


#[derive(Default, Debug, Clone)]
pub struct CarModel {
    pub latest_calculated_model_data_frames: Vec<(CarModelDataFrame, Instant)>,

    latest_received_positions: Vec<((f64, f64), Instant)>,
    latest_received_voltages: Vec<(f32, Instant)>,

    latest_send_wheel_pwms: Vec<(u8, Instant)>,
    latest_send_steering_pwms: Vec<(u8, Instant)>,
    latest_diff: (u8, u8),
    latest_mod: f64
}


impl CarModel {
    
    pub fn update(&mut self) {
        let instant_now = Instant::now();

        if self.latest_received_positions.len() < 2 {
            return;
        }

        let (last_localisation_pos, last_localisation_instant) = self.latest_received_positions.last().unwrap();
        let (second_last_locilisation_pos, second_last_locilisation_instant) = self.latest_received_positions[self.latest_received_positions.len() - 2];

        let mut model = CarModelDataFrame::empty();
        let (last_frame, last_instant) = if let Some((last_car_model_frame, last_car_model_instant)) = self.latest_calculated_model_data_frames.last() {
            if last_car_model_instant.elapsed() < last_localisation_instant.elapsed() {
                (last_car_model_frame.clone(), *last_car_model_instant)
            } else {
                model.position = *last_localisation_pos;
                model.orientation = last_car_model_frame.orientation;
                model.speed = last_car_model_frame.speed;
                (model, *last_localisation_instant)
            }
        } else {
            model.position = *last_localisation_pos;
            (model, *last_localisation_instant)
        }; // New Instant::now(), so you won't get 0 if you take the time difference

        let mut second_to_last_frame = &CarModelDataFrame::default();
        if self.latest_calculated_model_data_frames.len() > 1 {
            second_to_last_frame = &self.latest_calculated_model_data_frames[self.latest_calculated_model_data_frames.len() - 2].0;
        }

        
        let last_update_ran_time_passed = instant_now - last_instant;

        let acceleration = (ACCEL_CONSTANT_A + ACCEL_CONSTANT_B * self.latest_received_voltages.last().unwrap_or(&(0.0, instant_now)).0.powi(2) as f64) * (150 - self.latest_send_steering_pwms.last().unwrap_or(&(150, instant_now)).0) as f64;
        let target_speed = (((self.latest_send_steering_pwms.last().unwrap_or(&(150, instant_now)).0) as f64) - 150.0) * CAR_SPEED_TO_M_PER_SECOND_RATIO;

        let mut average_speed = 0.0;
        let mut end_speed = 0.0;

        let last_speed_calculated = last_frame.speed;

        if last_speed_calculated >= ((target_speed).abs() - 0.2) {
            average_speed = last_speed_calculated;
            end_speed = last_speed_calculated;
        }
        /* 
        else {
            end_speed = last_speed_calculated + (acceleration * ((last_update_ran_time_passed.as_millis() as f64) * 1.0e-3));
            average_speed = (end_speed + last_speed_calculated)/2.0;
        }

        */
        let mut net_distance = 0.0;
        
        let last_sent_steering_pwm = self.latest_send_steering_pwms.last().unwrap_or(&(150, instant_now)).0;
        let steering_angle = -((150 - last_sent_steering_pwm) as f64 * (0.41/50.0));

        let mut new_car_model_data_frame = CarModelDataFrame::empty();
        let mut radians = 0.0; 

        let loc_net_distance = ((last_localisation_pos.0 - second_last_locilisation_pos.0).powi(2) + (last_localisation_pos.1 - second_last_locilisation_pos.1).powi(2)).sqrt();
        

        if (steering_angle.abs() < STEERING_ANGLE_THRESHOLD) || (self.latest_received_positions.len() < 5) {
            net_distance = average_speed * (last_update_ran_time_passed.as_millis() as f64) * 1.0e-3;
            let x_diff: f64 = last_localisation_pos.0 - second_last_locilisation_pos.0;
            let y_diff: f64 = last_localisation_pos.1 - second_last_locilisation_pos.1;
            let localisation_time_diff = second_last_locilisation_instant.elapsed() - last_localisation_instant.elapsed();
        
            if loc_net_distance >= CAR_MODEL_MIN_LOCALISATION_DIST {
                let angle = y_diff.atan2(x_diff); // if both differences are zero, this method returns zero
                new_car_model_data_frame.orientation = (angle)  % (2.0 * std::f64::consts::PI);
                end_speed = loc_net_distance / ((localisation_time_diff.as_millis() as f64) * 1.0e-3);
                    
            }
            else{
                new_car_model_data_frame.orientation = last_frame.orientation;
                end_speed = loc_net_distance / ((localisation_time_diff.as_millis() as f64) * 1.0e-3);
            }

            
            
        } 
        else {
            let mut radius = LENGTH_BETWEEN_AXIS / steering_angle.sin();
            radians = (average_speed * steering_angle.sin() / LENGTH_BETWEEN_AXIS) * ((last_update_ran_time_passed.as_millis() as f64) * 1.0e-3);

            let net_distance_x;
            let net_distance_y;
            if radians > 0.0 {
                net_distance_x = radius * radians.cos() - radius;
                net_distance_y = radius * radians.sin();
            }
            else {
                net_distance_x = -(radius * radians.cos() - radius);
                net_distance_y = -(radius * radians.sin());
            }
            

            net_distance = (net_distance_x.powi(2) + net_distance_y.powi(2)).powf(0.5);

            new_car_model_data_frame.orientation = (last_frame.orientation + radians) % (2.0 * std::f64::consts::PI);

            let localisation_time_diff = second_last_locilisation_instant.elapsed() - last_localisation_instant.elapsed();
            if loc_net_distance >= CAR_MODEL_MIN_LOCALISATION_DIST {
                end_speed = loc_net_distance / ((localisation_time_diff.as_millis() as f64) * 1.0e-3);
            }
            else{
                end_speed = loc_net_distance / ((localisation_time_diff.as_millis() as f64) * 1.0e-3);
            }
        }
        



        new_car_model_data_frame.position.0 = last_frame.position.0 + net_distance * new_car_model_data_frame.orientation.cos();
        new_car_model_data_frame.position.1 = last_frame.position.1 + net_distance * new_car_model_data_frame.orientation.sin();
        
        new_car_model_data_frame.speed = end_speed;

        self.latest_calculated_model_data_frames.push((new_car_model_data_frame, instant_now));



    } 
    /*
    impl CarModel {
        pub fn update(&mut self) {
            let instant_now = Instant::now();
    
            if self.latest_received_positions.len() < 2 {
                return;
            }
    
            let (last_localisation_pos, last_localisation_instant) = self.latest_received_positions.last().unwrap();
            let (second_last_locilisation_pos, second_last_locilisation_instant) = self.latest_received_positions[self.latest_received_positions.len() - 2];
    
            let mut model = CarModelDataFrame::empty();
            let (last_frame, last_instant) = if let Some((last_car_model_frame, last_car_model_instant)) = self.latest_calculated_model_data_frames.last() {
                if last_car_model_instant.elapsed() < last_localisation_instant.elapsed() {
                    (last_car_model_frame.clone(), *last_car_model_instant)
                } else {
                    model.position = *last_localisation_pos;
                    model.orientation = last_car_model_frame.orientation;
                    model.speed = last_car_model_frame.speed;
                    (model, *last_localisation_instant)
                }
            } else {
                model.position = *last_localisation_pos;
                (model, *last_localisation_instant)
            }; // New Instant::now(), so you won't get 0 if you take the time difference
    
            let mut second_to_last_frame = &CarModelDataFrame::default();
            if self.latest_calculated_model_data_frames.len() > 1 {
                second_to_last_frame = &self.latest_calculated_model_data_frames[self.latest_calculated_model_data_frames.len() - 2].0;
            }
    
            
            let last_update_ran_time_passed = instant_now - last_instant;
    
            let target_speed = (((self.latest_send_steering_pwms.last().unwrap_or(&(150, instant_now)).0) as f64) - 150.0) * CAR_SPEED_TO_M_PER_SECOND_RATIO;

            let mut net_distance = 0.0;
            
            let mut new_car_model_data_frame = CarModelDataFrame::empty();
            let mut radians = 0.0; 
    
            let loc_net_distance = ((last_localisation_pos.0 - second_last_locilisation_pos.0).powi(2) + (last_localisation_pos.1 - second_last_locilisation_pos.1).powi(2)).sqrt();
            
            net_distance = last_frame.speed * (last_update_ran_time_passed.as_millis() as f64) * 1.0e-3;

            let x_diff: f64 = last_localisation_pos.0 - second_last_locilisation_pos.0;
            let y_diff: f64 = last_localisation_pos.1 - second_last_locilisation_pos.1;
            
            if loc_net_distance >= CAR_MODEL_MIN_LOCALISATION_DIST {
                let angle = y_diff.atan2(x_diff); // if both differences are zero, this method returns zero
                
                new_car_model_data_frame.orientation = angle;
                      
            }
            else{
                if self.latest_received_positions.len() > 4 {
                    new_car_model_data_frame.orientation = last_frame.orientation;
                }
                else{
                    new_car_model_data_frame.orientation = 0.0;
                }
            }
    
            let localisation_time_diff = second_last_locilisation_instant.elapsed() - last_localisation_instant.elapsed();
            
            let end_speed = loc_net_distance / ((localisation_time_diff.as_millis() as f64) * 1.0e-3);
                    
    
            new_car_model_data_frame.position.0 = last_frame.position.0 + net_distance * new_car_model_data_frame.orientation.cos();
            new_car_model_data_frame.position.1 = last_frame.position.1 + net_distance * new_car_model_data_frame.orientation.sin();
            
            new_car_model_data_frame.speed = end_speed;

            if self.latest_send_steering_pwms.len() >= 2 {
               const RADIANS_EXTRA: f64 = 0.3;
               let latest_pwm = self.latest_send_steering_pwms[self.latest_send_steering_pwms.len()-1].0;
               let second_latest_pwm = self.latest_send_steering_pwms[self.latest_send_steering_pwms.len()-2].0;
               let diff = (second_latest_pwm, latest_pwm);
               println!("{}, {}", latest_pwm, second_latest_pwm);
                if self.latest_diff != diff {
                    match latest_pwm {
                        100 => {
                            self.latest_mod = -RADIANS_EXTRA;
                        },
                        150 => {
                            self.latest_mod = 0.0;
                        },
                        200 => {
                            self.latest_mod = RADIANS_EXTRA;
                        },
                        _ => {}
                    }
                }
                self.latest_diff = diff;
            }
            // let latest_steering = self.latest_send_steering_pwms.last();
            // if let Some((latest_pwm, _)) = latest_steering {
            //     if *latest_pwm == 100 {
            //         new_car_model_data_frame.orientation -= RADIANS_EXTRA;
            //     } else if *latest_pwm == 200 {
            //         new_car_model_data_frame.orientation += RADIANS_EXTRA;
            //     }
            // }
    
            self.latest_calculated_model_data_frames.push((new_car_model_data_frame, instant_now));
    
    
    
        }
    */


    pub fn get_latest_frame(&self) -> Option<CarModelDataFrame> {
        let len = self.latest_calculated_model_data_frames.len();
        if len != 0 {
            let mut frame = self.latest_calculated_model_data_frames[len-1].0.clone();
            frame.orientation += self.latest_mod;
            Some(frame)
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