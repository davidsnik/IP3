use plotters::prelude::ErrorBar;
use tokio::time::Instant;

use std::f64::consts::PI;

use crate::{constants::{ARENA_HEIGHT, ARENA_WIDTH, LENGTH_BETWEEN_AXIS, STEERING_CAR_MIN_DIST_FROM_OBS, STEERING_CAR_PAUSE_TIME}, gui::Mode, serial::SerialSenderMessage};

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

    latest_stop_instant: Option<Instant>,
    latest_coord_i: usize
}

impl CarSteering {
    pub fn new(steering_mode: CarSteeringMode) -> Self {
        Self { 
            steering_mode, 
            latest_send_wheel_pwm: 150,
            latest_send_steering_pwm: 150,
            latest_stop_instant: None,
            latest_coord_i: 0
        }
    }

    pub fn dubins(start_point: (f64, f64), target_coords: (f64, f64), car_data: &CarModelDataFrame) -> f64 {

        let end_position = target_coords;
        let orientation = car_data.orientation;
        let radius = LENGTH_BETWEEN_AXIS/(0.41f64).sin();

        let start_center_right = [start_point.0 + radius * orientation.cos(), start_point.1 - radius * orientation.sin()];
        let start_center_left = [start_point.0 - radius * orientation.cos(), start_point.1 + radius * orientation.sin()];

        let mut diff_center_right = Vec::new();
        let mut diff_center_left = Vec::new();
        let mut diff_center_left_right = Vec::new();
        let mut diff_center_right_left = Vec::new();

        let mut i = 0;
        while i <= 7 {
            let final_orientation = (i as f64) * 0.25*PI;
            let end_center_right = [end_position.0 + radius * final_orientation.cos(), end_position.1 - radius * final_orientation.sin()];
            let end_center_left = [end_position.0 - radius * final_orientation.cos(), end_position.1 + radius * final_orientation.sin()];

            diff_center_right.push(((end_center_right[0] - start_center_right[0]).powi(2) + (end_center_right[1] - start_center_right[1]).powi(2)).sqrt());
            diff_center_left.push(((end_center_left[0] - start_center_left[0]).powi(2) + (end_center_left[1] - start_center_left[1]).powi(2)).sqrt());
            diff_center_left_right.push(((end_center_right[0] - start_center_left[0]).powi(2) + (end_center_right[1] - start_center_left[1]).powi(2)).sqrt());
            diff_center_right_left.push(((end_center_left[0] - start_center_right[0]).powi(2) + (end_center_left[1] - start_center_right[1]).powi(2)).sqrt());

            i += 1;
        }

        let min_values = [*diff_center_right.iter().min_by(|a, b| a.partial_cmp(b).expect("Tried to compare a NaN")).unwrap(), *diff_center_left.iter().min_by(|a, b| a.partial_cmp(b).expect("Tried to compare a NaN")).unwrap(), *diff_center_left_right.iter().min_by(|a, b| a.partial_cmp(b).expect("Tried to compare a NaN")).unwrap(), *diff_center_right_left.iter().min_by(|a, b| a.partial_cmp(b).expect("Tried to compare a NaN")).unwrap()];
        let min_value = *min_values.iter().min_by(|a, b| a.partial_cmp(b).expect("Tried to compare a NaN")).unwrap();

        return min_value;
    }

    pub fn cost_node(h_dubin: f64, h_a_search: f64, direction: i32, error_indicator: bool) -> f64 {

        let g_cost;
        let error_cost = 1000.0;

        if direction == 1 {
            g_cost = 10.0e-2;
        }
        else if direction == -1 {
            g_cost = 10.0e-2;
        }
        else {
            g_cost = 8.02e-2;
        }

        let mut total_cost= g_cost + h_dubin + h_a_search;
        if error_indicator {
            total_cost += error_cost;
        }

        return total_cost;
    }
    
    pub fn pyth_distance(coords: (f64, f64), end: (f64, f64)) -> f64 {
        let distance = ((end.0 - coords.0).powi(2) + (end.1 - coords.1).powi(2)).powf(0.5);
        
        return distance;
    }

    pub fn is_in_field((x, y): (f64, f64)) -> bool {
        if x >= 0.0 && x <= ARENA_WIDTH && y >= 0.0 && y <= ARENA_HEIGHT {
            true
        } else {
            false
        }
    }

    pub fn is_in_obstacle_radius(coords: (f64, f64), obstacles: &Vec<(f64, f64)>) -> bool {
        for &ob in obstacles.iter() {
            if Self::pyth_distance(coords, ob) <= STEERING_CAR_MIN_DIST_FROM_OBS {
                return true;
            }
        }
        return false;
    }

    fn round_to_n_decimal_places(value: f64, n: usize) -> f64 {
        let factor = 10f64.powi(n as i32);
        (value * factor).round()/factor
    }
    
    pub fn a_search(start_position: (f64, f64), end_point: (f64, f64), obstacles: &Vec<(f64, f64)>) -> f64 {
        const STEP_SIZE: f64 = 1.0e-2;
    
        let mut result: f64 = 0.0;
        let mut error_mark = [false, false, false, false];
        
        let finish = end_point;
        let mut start  = start_position;
        let mut previous_coords = Vec::new();
        
        loop {
    
            let next_up = (Self::round_to_n_decimal_places(start.0, 2), Self::round_to_n_decimal_places(start.1 + STEP_SIZE, 2));
            let next_l = (Self::round_to_n_decimal_places(start.0 - STEP_SIZE, 2), Self::round_to_n_decimal_places(start.1, 2));
            let next_r = (Self::round_to_n_decimal_places(start.0 + STEP_SIZE, 2), Self::round_to_n_decimal_places(start.1, 2));
            let next_down = (Self::round_to_n_decimal_places(start.0, 2), Self::round_to_n_decimal_places(start.1 - STEP_SIZE, 2));
    
            let next = [next_up, next_l, next_r, next_down];
    
            for i in 0..4 {
                previous_coords.insert(0, next[i]);
            }
    
            let mut a_costs = [0.0; 4];
    
            for (i, &next_pos) in next.iter().enumerate() {
                a_costs[i] += Self::pyth_distance(next_pos, finish);
                if previous_coords.len() > 4 {
                    for j in 4..previous_coords.len() {
                        if next[i] == previous_coords[j] {
                            a_costs[i] = 1.0e4;
                        }
                    }
                }
    
                if !Self::is_in_field(next_pos) {
                    a_costs[i] = 1.0e3;
    
                }
    
                if Self::is_in_obstacle_radius(next_pos, obstacles) {
                    a_costs[i] = 1.0e2;
                }
    
                if !Self::is_in_field(next_pos) || Self::is_in_obstacle_radius(next_pos, obstacles) {
                    error_mark[i] = true;
                }
                else {
                    error_mark[i] = false;
                }
    
            }
    
            let min_cost = a_costs.iter().enumerate().min_by(|(_, x), (_, y)| x.total_cmp(y)).map(|(index, _)| index).unwrap();
            if Self::pyth_distance(start, finish) >= 10.0e-2 {
                if error_mark[min_cost] == false {
                    result += STEP_SIZE;
                    match min_cost {
                        0 => start = next_up,
                        1 => start = next_l,
                        2 => start = next_r,
                        3 => start = next_down,
                        _ => panic!(),
                    }
                } else {
                    result += 1.0;
                    match min_cost {
                        0 => start = next_up,
                        1 => start = next_l,
                        2 => start = next_r,
                        3 => start = next_down,
                        _ => panic!(),
                    }  
                }
            } else {
                break;
            }
        }
        
            
        return result;
    }

    pub fn steer(&mut self, latest_frame: Option<CarModelDataFrame>, latest_obstacles: Option<Vec<(f64, f64)>>) -> Option<Vec<SerialSenderMessage>> { // returns none if finished
        if latest_frame.is_none() {
            return Some(vec![])
        }
        let latest_frame = latest_frame.unwrap();
        
        if self.latest_stop_instant.is_some() {
            let stop_duration = Instant::now() - *(self.latest_stop_instant.as_ref().unwrap());
            if stop_duration.as_millis() >= STEERING_CAR_PAUSE_TIME {
                self.latest_stop_instant = None;
            } else {
                return Some(vec![]);
            }
        }

        let end_points= match &self.steering_mode {
            CarSteeringMode::ChallengeA { target_coords } => vec![*target_coords],
            CarSteeringMode::ChallengeB { target_coords_a, target_coords_b } => vec![*target_coords_a, *target_coords_b],
            CarSteeringMode::ChallengeC { target_coords } => vec![*target_coords],
            CarSteeringMode::ChallengeD { target_coords } => vec![*target_coords],
            CarSteeringMode::FreeChallenge { target_coords } => target_coords.clone(),
        };

        let end_point = end_points[self.latest_coord_i];

        let next_straight = (latest_frame.position.0 + 10.0e-2 * latest_frame.orientation.cos(), latest_frame.position.1 + 10.0e-2 * latest_frame.orientation.sin()); 
        let next_left = (latest_frame.position.0 + 10.0e-2 * latest_frame.orientation.cos() - 0.74e-2 * latest_frame.orientation.sin(), latest_frame.position.1 + 10.0e-2 * latest_frame.orientation.sin() + 0.74e-2 * latest_frame.orientation.cos());
        let next_right = (latest_frame.position.0 + 10.0e-2 * latest_frame.orientation.cos() + 0.74e-2 * latest_frame.orientation.sin(), latest_frame.position.1 + 10.0e-2 * latest_frame.orientation.sin() - 0.74e-2 * latest_frame.orientation.sin());
        let next_back =  (-latest_frame.position.0 + 10.0e-2 * latest_frame.orientation.cos(), -latest_frame.position.1 + 10.0e-2 * latest_frame.orientation.sin());

        let next = [next_straight, next_left, next_right, next_back];

        let mut costs = [0.0; 4];

        for (i, dir) in (0..4).zip([1, 0, 0, -1]) {
            let dubins = Self::dubins(next[i], end_point, &latest_frame);
            let a_search = Self::a_search(next[i], end_point, latest_obstacles.as_ref().unwrap_or(&vec![]));
            let error = if !Self::is_in_field(next[i]) || Self::is_in_obstacle_radius(next[i], latest_obstacles.as_ref().unwrap_or(&vec![])) {
                true
            } else {
                false
            };
            costs[i] = Self::cost_node(dubins, a_search, dir, error);
        }

        let pyth_distance = ((latest_frame.position.0 - end_point.0).powi(2) + (latest_frame.position.1 - end_point.1).powi(2)).powf(0.5);

        if pyth_distance < 50.0e-2 && (self.latest_coord_i + 1) == end_points.len() {
            None
        } else if pyth_distance < 50.0e-2 {
            self.latest_stop_instant = Some(Instant::now());
            self.latest_coord_i += 1;
            Some(vec![SerialSenderMessage::ChangeMotorPWM(150), SerialSenderMessage::ChangeDirectionPWM(150)])
        } else {
            let min_index = costs.iter().enumerate().min_by(|(_, x), (_, y)| x.total_cmp(y)).map(|(index, _)| index).unwrap();    
            match min_index {
                0 => {Some(vec![SerialSenderMessage::ChangeMotorPWM(156), SerialSenderMessage::ChangeDirectionPWM(150)])},
                1 => {Some(vec![SerialSenderMessage::ChangeMotorPWM(156), SerialSenderMessage::ChangeDirectionPWM(200)])},
                2 => {Some(vec![SerialSenderMessage::ChangeMotorPWM(156), SerialSenderMessage::ChangeDirectionPWM(100)])},
                3 => {Some(vec![SerialSenderMessage::ChangeMotorPWM(144), SerialSenderMessage::ChangeDirectionPWM(150)])},
                _ => panic!()
            }
        }
    }

    pub fn set_wheel_pwm(&mut self, pwm: u8) {
        self.latest_send_wheel_pwm = pwm;
    }

    pub fn set_steering_pwm(&mut self, pwm: u8) {
        self.latest_send_steering_pwm = pwm;
    }
}