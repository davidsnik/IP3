use tokio::time::Instant;

use std::f64::r#const::PI;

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

    pub fn dubins(start_point: (f64, f64), target_coords: (f64, f64), car_data: Option<CarModelDataFrame>) -> f64 {
        let mut rsr = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let mut rsl = [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];

        let mut i = 1.0;
        while i <= 8.0 {
            let mut angle = car_data.orientation - i * 0.25 * PI;
            let straight_length_rsr: f64 = ((target_coords.0 - car_data.radius * angle.sin() - start_point.0).powf(2.0) + (target_coords.1 + car_data.radius * angle.cos() - car_data.radius - start_point.1).powf(2.0)).powf(0.5);
            let straight_length_rsl: f64 = ((target_coords.0 - car_data.radius * angle.sin() - car_data.radius - start_point.0).powf(2.0) + (target_coords.1 + car_data.radius * angle.cos() - start_point.1).powf(2.0) - (4.0 * car_data.radius).powf(2.0)).powf(0.5);
            rsr[i] = straight_length_rsr + angle * car_data.radius;
            rsl[i] = straight_length_rsl - (2.0 * ((target_coords.1 + car_data.radius * angle.cos() - start_point.1) / (target_coords.0 - car_data.radius * angle.sin() - car_data.radius - start_point.0).atan2() + (2.0 * car_data.radius) / (straight_length_rsl)).atan2()) * car_data.radius;
            i += 1.0;
        }

        let min_rsr = *rsr.iter().min().unwrap();
        let min_rsl = *rsl.iter().min().unwrap();
        let dubins_path = 0.0;

        if min_rsr < min_rsl {
            dubins_path = min_rsr;
        }
        else if min_rsr > min_rsl {
            dubins_path = min_rsl;
        }
        else {
            dubins_path = min_rsr;
        }

        return dubins_path;
    }

    pub fn cost_node(h_dubin: f64, direction: i32) -> f64 {

        let g_cost;

        if direction == 1 {
            g_cost = 10.0;
        }
        else if direction == -1 {
            g_cost = 20.0;
        }
        else {
            g_cost = 10.0364;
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
        let end_point = self.steering_mode.ChallengeA.target_coords; //select a challenge don't know how

        let mut next_straight = (latest_frame.position.0 + 10 * latest_frame.orientation.cos(), latest_frame.position.1 + 10 * latest_frame.orientation.sin()); 
        let mut next_left = (latest_frame.position.0 + 10 * latest_frame.orientation.cos() - 0.74 * latest_frame.orientation.sin(), latest_frame.position.1 + 10 * latest_frame.orientation.sin() + 0.74 * latest_frame.orientation.cos());
        let mut next_right = (latest_frame.position.0 + 10 * latest_frame.orientation.cos() + 0.74 * latest_frame.orientation.sin(), latest_frame.position.1 + 10 * latest_frame.orientation.sin() + 0.74 * latest_frame.orientation.sin());
        let mut next_back =  (-latest_frame.position.0 + 10 * latest_frame.orientation.cos(), -latest_frame.position.1 + 10 * latest_frame.orientation.sin());

        let mut dubin_straight = Self::dubins(next_straight, end_point, latest_frame.orientation);
        let mut dubin_left = Self::dubins(next_left, end_point, latest_frame.orientation);
        let mut dubin_right = Self::dubins(next_right, end_point, latest_frame.orientation);
        let mut dubin_back = Self::dubins(next_back, end_point, latest_frame.orientation);

        let mut cost_straight = Self::cost_node(dubin_straight, 1);
        let mut cost_left = Self::cost_node(dubin_left, 0);
        let mut cost_right = Self::cost_node(dubin_right, 0);
        let mut cost_back = Self::cost_node(dubin_back, -1); 

        let mut command_send;
        let mut pyth_distance = ((latest_frame.position.0 - end_point.0).powi(2) + (latest_frame.position.1 - end_point.1).powi(2)).powf(0.5);

        if pyth_distance < 5 {
            command_send = ("M150", "R150");
        }
        else {
            let costs = [&cost_straight, &cost_left, &cost_right, &cost_back];
            let min_index = costs.iter().enumerate().min_by(|(_, x), (_, y)| x.total_cmp(y)).map(|(index, _)| index).unwrap();    
            match min_index {
                0 => {("M160", "R150")},
                1 => {("M160", "R135")},
                2 => {("M160", "R165")},
                3 => {("M140", "R150")},
                _ => panic!()
            }
            command_send = min_index;
        }

        return command_send;
    }

    pub fn set_wheel_pwm(&mut self, pwm: u8) {
        self.latest_send_wheel_pwm = Some(pwm);
    }

    pub fn set_steering_pwm(&mut self, pwm: u8) {
        self.latest_send_steering_pwm = Some(pwm);
    }
}