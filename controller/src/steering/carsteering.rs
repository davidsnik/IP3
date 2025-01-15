use tokio::time::Instant;

use std::f64::consts::PI;

use crate::{constants::LENGTH_BETWEEN_AXIS, gui::Mode, serial::SerialSenderMessage};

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

    latest_send_wheel_pwm: u8,
    latest_send_steering_pwm: u8,
}

impl CarSteering {
    pub fn new(steering_mode: CarSteeringMode) -> Self {
        Self { 
            steering_mode, 
            latest_send_wheel_pwm: 150,
            latest_send_steering_pwm: 150,
        }
    }

    pub fn dubins(&self, start_point: (f64, f64), target_coords: (f64, f64), car_data: &CarModelDataFrame) -> f64 {
        let mut rsr = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        //let mut rsl = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];

        let radius = LENGTH_BETWEEN_AXIS / (0.41 as f64).sin();

        let mut i = 0;
        while i <= 7 {
            let angle = car_data.orientation - (i as f64) * 0.25 * PI;
            let x = target_coords.0 - start_point.0;
            let y = target_coords.1 - start_point.1;

            rsr[i] = {
                let ls = ((x - radius * angle.sin()).powi(2) + (y + radius * angle.cos() - radius).powi(2)).sqrt();
                let teta1 = (y + radius * angle.cos() - radius).atan2(x - radius * angle.sin()) % (2.0 * PI);
                let teta2 = (angle - teta1) % (2.0 * PI);
                ls + radius * (teta1 + teta2)
            };


            /*rsl[i] = {
                let lcc = ((x - radius * angle.sin() - radius).powi(2) + (y + radius * angle.cos())).sqrt();
                let ls = (lcc.powi(2) - 4.0 * radius.powi(2)).sqrt();
                let zeta1 = (y + radius * angle.cos()).atan2(x - radius * angle.sin() - radius);
                let zeta2 = (2.0 * radius).atan2(ls);
                let teta1 = (-zeta1 + zeta2 + (car_data.orientation)) % (2.0 * PI);
                let teta2 = (angle + teta1 - (car_data.orientation)) % (2.0 * PI);
                ls + (teta1 + teta2) * radius
            };*/
            i += 1;
        }

        let min_rsr = rsr.into_iter().min_by(|a, b| a.partial_cmp(b).expect("Tried to compare a NaN")).unwrap();
        //let min_rsl = rsl.into_iter().min_by(|a, b| a.partial_cmp(b).expect("Tried to compare a NaN")).unwrap();
        let mut dubins_path = min_rsr;

        /*if min_rsr < min_rsl {
            dubins_path = min_rsr;
        }
        else if min_rsr > min_rsl {
            dubins_path = min_rsl;
        }
        else {
            dubins_path = min_rsr;
        }*/

        return dubins_path;
    }

    pub fn cost_node(h_dubin: f64, direction: i32) -> f64 {

        let g_cost;

        if direction == 1 {
            g_cost = 10.0e-2;
        }
        else if direction == -1 {
            g_cost = 10.0e-2;
        }
        else {
            g_cost = 10.0364e-2;
        }

        let total_cost = g_cost + h_dubin;

        return total_cost;
    }
    
    pub fn pyth_distance(coords: (f64, f64), end: (f64, f64)) -> f64 {
        let distance = ((end.0 - coords.0).powi(2) + (end.1 - coords.1).powi(2)).powf(0.5);
        
        return distance;
    }

    /* pub fn a_search(start_coords: (f64, f64), end_point: (f64, f64), center_obstacle: (f64, f64)) -> Option<f64> {
        let cost = 5.0;

        let start = start_coords;

        let mut next_up = (start.0, start.1 + 5.0);
        let mut next_l = (start.0 - 5.0, start.1);
        let mut next_r = (start.0 + 5.0, start.1);
        let mut next_down = (start.0, start.1 - 5.0);

        let mut cost_up = cost + Self::pyth_distance(next_up, end_point);
        let mut cost_l = cost + Self::pyth_distance(next_l, end_point);
        let mut cost_r = cost + Self::pyth_distance(next_r, end_point);
        let mut cost_down = cost + Self::pyth_distance(next_down, end_point);

        let mut result: f64;

        if pyth_distance(start, end_point) < 2.5 {
            result = result;
        }
        else {
            let a_costs = [&cost_up, &cost_l, &cost_r, &cost_down];
            let min_cost = a_costs.iter().enumerate().min_by(|(_, x), (_, y)| x.total_cmp(y)).map(|(index, _)| index).unwrap();
            match min_cost {
                0 => 
            }
        } 
            

        // TODO (Challenge C and D)
        None
    } */

    pub fn steer(&mut self, latest_frame: Option<CarModelDataFrame>, latest_obstacles: Option<Vec<(f64, f64)>>) -> Option<Vec<SerialSenderMessage>> { // returns none if finished
        if latest_frame.is_none() {
            return Some(vec![])
        }
        let latest_frame = latest_frame.unwrap();

        
        let end_point = match &self.steering_mode {
            CarSteeringMode::ChallengeA { target_coords } => vec![*target_coords],
            CarSteeringMode::ChallengeB { target_coords_a, target_coords_b } => vec![*target_coords_a, *target_coords_b],
            CarSteeringMode::ChallengeC { target_coords } => vec![*target_coords],
            CarSteeringMode::ChallengeD { target_coords } => vec![*target_coords],
            CarSteeringMode::FreeChallenge { target_coords } => target_coords.clone(),
        };
        let end_point = end_point[0];

        let mut next_straight = (latest_frame.position.0 + 10.0e-2 * latest_frame.orientation.cos(), latest_frame.position.1 + 10.0e-2 * latest_frame.orientation.sin()); 
        let mut next_left = (latest_frame.position.0 + 10.0e-2 * latest_frame.orientation.cos() - 0.74e-2 * latest_frame.orientation.sin(), latest_frame.position.1 + 10.0e-2 * latest_frame.orientation.sin() + 0.74e-2 * latest_frame.orientation.cos());
        let mut next_right = (latest_frame.position.0 + 10.0e-2 * latest_frame.orientation.cos() + 0.74e-2 * latest_frame.orientation.sin(), latest_frame.position.1 + 10.0e-2 * latest_frame.orientation.sin() + 0.74e-2 * latest_frame.orientation.sin());
        let mut next_back =  (-latest_frame.position.0 + 10.0e-2 * latest_frame.orientation.cos(), -latest_frame.position.1 + 10.0e-2 * latest_frame.orientation.sin());

        let mut dubin_straight = Self::pyth_distance(next_straight, end_point);
        let mut dubin_left = Self::pyth_distance(next_left, end_point);
        let mut dubin_right = Self::pyth_distance(next_right, end_point);
        let mut dubin_back = Self::pyth_distance(next_back, end_point);

        let mut cost_straight = Self::cost_node(dubin_straight, 1);
        let mut cost_left = Self::cost_node(dubin_left, 0);
        let mut cost_right = Self::cost_node(dubin_right, 0);
        let mut cost_back = Self::cost_node(dubin_back, -1); 

        let mut command_send;
        let mut pyth_distance = ((latest_frame.position.0 - end_point.0).powi(2) + (latest_frame.position.1 - end_point.1).powi(2)).powf(0.5);

        if pyth_distance < 5.0e-2 {
            command_send = None;
        }
        else {
            let costs = [&cost_straight, &cost_left, &cost_right, &cost_back];
            let min_index = costs.iter().enumerate().min_by(|(_, x), (_, y)| x.total_cmp(y)).map(|(index, _)| index).unwrap();    
            command_send = match min_index {
                0 => {Some(vec![SerialSenderMessage::ChangeMotorPWM(160), SerialSenderMessage::ChangeDirectionPWM(150)])},
                1 => {Some(vec![SerialSenderMessage::ChangeMotorPWM(160), SerialSenderMessage::ChangeDirectionPWM(200)])},
                2 => {Some(vec![SerialSenderMessage::ChangeMotorPWM(160), SerialSenderMessage::ChangeDirectionPWM(100)])},
                3 => {Some(vec![SerialSenderMessage::ChangeMotorPWM(140), SerialSenderMessage::ChangeDirectionPWM(150)])},
                _ => panic!()
            };     
        }

        return command_send;
    }

    pub fn set_wheel_pwm(&mut self, pwm: u8) {
        self.latest_send_wheel_pwm = pwm;
    }

    pub fn set_steering_pwm(&mut self, pwm: u8) {
        self.latest_send_steering_pwm = pwm;
    }
}