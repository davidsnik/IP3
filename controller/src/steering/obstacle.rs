use std::f64::consts::PI;

use tokio::time::Instant;


use crate::constants::{ARENA_HEIGHT, ARENA_WIDTH, CAR_DIST_BEACON_TO_FRONT, CAR_DIST_FRONT_TO_ULTRASONE_DIST};

use super::carmodel::CarModelDataFrame;


pub enum UltrasoneSide {
    Left,
    Right
}

struct ObstacleScanData {
    side: UltrasoneSide,
    scan_dist: f64,
    car_pos: (f64, f64),
    car_orient: f64,
    obstacle_pos: (f64, f64)
}

// TODO filter out bad scans of ultrasone?

impl ObstacleScanData {
    fn new(side: UltrasoneSide, dist: u16, car_pos: (f64, f64), car_orient: f64) -> Option<ObstacleScanData> {
        let scan_dist = (dist as f64) / 100.0;
        let mut obstacle_pos = (car_pos.0 + ((scan_dist + CAR_DIST_BEACON_TO_FRONT) * car_orient.cos()),
            car_pos.1 + ((scan_dist + CAR_DIST_BEACON_TO_FRONT) * car_orient.sin()));
        match side {
            // TODO incorporate measurement error offset if any
            UltrasoneSide::Left => {
                obstacle_pos.0 += CAR_DIST_FRONT_TO_ULTRASONE_DIST * (car_orient + (PI / 2.0)).cos();
                obstacle_pos.1 += CAR_DIST_FRONT_TO_ULTRASONE_DIST * (car_orient + (PI / 2.0)).sin();
            },
            UltrasoneSide::Right => {
                obstacle_pos.0 += CAR_DIST_FRONT_TO_ULTRASONE_DIST * (car_orient - (PI / 2.0)).cos();
                obstacle_pos.1 += CAR_DIST_FRONT_TO_ULTRASONE_DIST * (car_orient - (PI / 2.0)).sin();
            }
        }

        if obstacle_pos.0 >= 0.0 && obstacle_pos.0 <= ARENA_WIDTH && 
        obstacle_pos.1 >= 0.0 && obstacle_pos.1 <= ARENA_HEIGHT {
            Some(ObstacleScanData {
                side,
                scan_dist,
                car_pos,
                car_orient,
                obstacle_pos,
            })
        } else {
            None
        }
    }
}


#[derive(Default)]
struct ObstacleGroup {
    
}


#[derive(Default)]
pub struct ObstacleDetector {
    
}

impl ObstacleDetector {
    pub fn predict_obstacle_positions(&self) -> Option<Vec<(f64, f64)>> {
        // TODO
        None
    }

    pub fn set_ultrasone(&mut self, dist: u16, latest_frame: CarModelDataFrame, side: UltrasoneSide) {
        // TODO
        if latest_frame.position.is_none() || latest_frame.orientation.is_none() {
            return;
        }

        let data = ObstacleScanData::new(side, dist, latest_frame.position.unwrap(), latest_frame.orientation.unwrap());
        if data.is_none() {
            return;
        }
        let data = data.unwrap();


    }
}