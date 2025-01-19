use plotters::prelude::ErrorBar;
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

    pub fn dubins(start_point: (f64, f64), target_coords: (f64, f64), car_data: &CarModelDataFrame) -> f64 {

    let end_position = target_coords;
    let orientation = car_data.orientation;
    let radius = 0.85;

    let start_center_right = [start_point.0 + radius * orientation.cos(), start_point.1 - radius * orientation.sin()];
    let start_center_left = [start_point.0 - radius * orientation.cos(), start_point.1 + radius - orientation.sin()];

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

    pub fn cost_node(h_dubin: f64, direction: i32, error_indicator: u8) -> f64 {

        let g_cost;
        let error_cost = 1000.0;

        if direction == 1 {
            g_cost = 10.0e-2;
        }
        else if direction == -1 {
            g_cost = 10.0e-2;
        }
        else {
            g_cost = 10.0364e-2;
        }

        let total_cost: f64;
        if error_indicator == 0 {
            total_cost = g_cost + h_dubin;
        }
        else {
            total_cost = error_cost;
        }

        return total_cost;
    }
    
    pub fn pyth_distance(coords: (f64, f64), end: (f64, f64)) -> f64 {
        let distance = ((end.0 - coords.0).powi(2) + (end.1 - coords.1).powi(2)).powf(0.5);
        
        return distance;
    }

    pub fn a_search(start_coords: (f64, f64) , end_point: (f64, f64), center_obstacle: (f64, f64)) -> Option<f64> {
        let cost = 5.0;
    
        let finish = end_point;
        let mut start  = start_coords;
        
    
        let next_up = (start.0, start.1 + 5.0);
        let next_l = (start.0 - 5.0, start.1);
        let next_r = (start.0 + 5.0, start.1);
        let next_down = (start.0, start.1 - 5.0);
    
        let cost_up = cost + pyth_distance(next_up, end_point);
        let cost_l = cost + pyth_distance(next_l, end_point);
        let cost_r = cost + pyth_distance(next_r, end_point);
        let cost_down = cost + pyth_distance(next_down, end_point);
    
        let mut result: f64 = 0.0;
        if pyth_distance(start, finish) >= 2.5 {
            let result = &result + 10.0;
            let a_costs = [&cost_up, &cost_l, &cost_r, &cost_down];
            let min_cost = a_costs.iter().enumerate().min_by(|(_, x), (_, y)| x.total_cmp(y)).map(|(index, _)| index).unwrap();
            match min_cost {
                0 => start.1 = start.1 + next_up.1,
                1 => start.0 = start.0 + next_l.0,
                2 => start.0 = start.0 + next_r.0,
                3 => start.1 = start.1 + next_down.1,
                _ => panic!(),
            }
        }
        else {
            result = &result + 0.0;
        } 
            
    
        // TODO (Challenge C and D)
        return Some(result);
    }

    pub fn steer(&mut self, latest_frame: Option<CarModelDataFrame>, latest_obstacles: Option<Vec<(f64, f64)>>) -> Option<Vec<SerialSenderMessage>> { // returns none if finished
        if latest_frame.is_none() {
            return Some(vec![])
        }
        let latest_frame = latest_frame.unwrap();

        
        let end_point= match &self.steering_mode {
            CarSteeringMode::ChallengeA { target_coords } => vec![*target_coords],
            CarSteeringMode::ChallengeB { target_coords_a, target_coords_b } => vec![*target_coords_a, *target_coords_b],
            CarSteeringMode::ChallengeC { target_coords } => vec![*target_coords],
            CarSteeringMode::ChallengeD { target_coords } => vec![*target_coords],
            CarSteeringMode::FreeChallenge { target_coords } => target_coords.clone(),
        };

        let mut obstacle_distances_straight = Vec::new();
        let mut obstacle_distances_left = Vec::new();
        let mut obstacle_distances_right = Vec::new();
        let mut obstacle_distances_back = Vec::new();
        

        let i = 0;
        while i <= end_point.len() {
            let end_point = end_point[i];
            let mut error_straight: u8 = 0;
            let mut error_left: u8 = 0;
            let mut error_right: u8 = 0;
            let mut error_back: u8 = 0;

            let mut next_straight = (latest_frame.position.0 + 10.0e-2 * latest_frame.orientation.cos(), latest_frame.position.1 + 10.0e-2 * latest_frame.orientation.sin()); 
            let mut next_left = (latest_frame.position.0 + 10.0e-2 * latest_frame.orientation.cos() - 0.74e-2 * latest_frame.orientation.sin(), latest_frame.position.1 + 10.0e-2 * latest_frame.orientation.sin() + 0.74e-2 * latest_frame.orientation.cos());
            let mut next_right = (latest_frame.position.0 + 10.0e-2 * latest_frame.orientation.cos() + 0.74e-2 * latest_frame.orientation.sin(), latest_frame.position.1 + 10.0e-2 * latest_frame.orientation.sin() + 0.74e-2 * latest_frame.orientation.sin());
            let mut next_back =  (-latest_frame.position.0 + 10.0e-2 * latest_frame.orientation.cos(), -latest_frame.position.1 + 10.0e-2 * latest_frame.orientation.sin());
            
            // Vector of distances to each obstacle
            for straight in latest_obstacles {
                obstacle_distances_straight.push(Self::pyth_distance(next_straight, straight));
            }
            for left in latest_obstacles {
                obstacle_distances_left.push(Self::pyth_distance(next_left, left));
            }
            for right in latest_obstacles {
                obstacle_distances_right.push(Self::pyth_distance(next_right, right));
            }
            for back in latest_obstacles {
                obstacle_distances_back.push(Self::pyth_distance(next_back, back));
            }

            // Minimal distance from any object
            let min_obstacle_distance_straight = *obstacle_distances_straight.iter().min_by(|a, b| a.partial_cmp(b).expect("Tried to compare a NaN")).unwrap();
            let min_obstacle_distance_left  = *obstacle_distances_left.iter().min_by(|a, b| a.partial_cmp(b).expect("Tried to compare a NaN")).unwrap();
            let min_obstacle_distance_right = *obstacle_distances_right.iter().min_by(|a, b| a.partial_cmp(b).expect("Tried to compare a NaN")).unwrap();
            let min_obstacle_distance_back = *obstacle_distances_back.iter().min_by(|a, b| a.partial_cmp(b).expect("Tried to compare a NaN")).unwrap();

            if (next_straight.0 <= 0.0) | (next_straight.0 >= 4.6) | (next_straight.1 <= 0.0) | (next_straight >= 4.6) | (min_obstacle_distance_straight < 40.0) == true {
                error_straight = 1;
            }
            else {
                error_straight = 0;
            }
            if (next_left.0 <= 0.0) | (next_left.0 >= 4.6) | (next_left.1 <= 0.0) | (next_left >= 4.6) | (min_obstacle_distance_left < 40.0) == true {
                error_left = 1;
            }
            else {
                error_left = 0;
            }
            if (next_right.0 <= 0.0) | (next_right.0 >= 4.6) | (next_right.1 <= 0.0) | (next_right >= 4.6) | (min_obstacle_distance_right < 40.0) == true {
                error_right = 1;
            }
            else {
                error_right = 0;
            }
            if (next_back.0 <= 0.0) | (next_back.0 >= 4.6) | (next_back.1 <= 0.0) | (next_back >= 4.6) | (min_obstacle_distance_back < 40.0) == true {
                error_back = 1;
            }
            else {
                error_back = 0;
            }

            let mut dubin_straight = Self::dubins(next_straight, end_point, &latest_frame);
            let mut dubin_left = Self::dubins(next_left, end_point, &latest_frame);
            let mut dubin_right = Self::dubins(next_right, end_point, &latest_frame);
            let mut dubin_back = Self::dubins(next_back, end_point, &latest_frame);

            let mut cost_straight = Self::cost_node(dubin_straight, 1, error_straight);
            let mut cost_left = Self::cost_node(dubin_left, 0, error_left);
            let mut cost_right = Self::cost_node(dubin_right, 0, error_right);
            let mut cost_back = Self::cost_node(dubin_back, -1, error_back); 

            let mut command_send;
            let mut pyth_distance = ((latest_frame.position.0 - end_point.0).powi(2) + (latest_frame.position.1 - end_point.1).powi(2)).powf(0.5);

            if (pyth_distance < 5.0e-2) & (i == end_point.len()) == true {
                command_send = None;
            }
            else if pyth_distance < 5.0e-2 {
                command_send = {Some(vec![SerialSenderMessage::ChangeMotorPWM(150), SerialSenderMessage::ChangeDirectionPWM(150)])};
                i += 1;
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
    }

    pub fn set_wheel_pwm(&mut self, pwm: u8) {
        self.latest_send_wheel_pwm = pwm;
    }

    pub fn set_steering_pwm(&mut self, pwm: u8) {
        self.latest_send_steering_pwm = pwm;
    }
}