use std::f64::consts::PI;

use tokio::time::Instant;


use crate::constants::{ARENA_HEIGHT, ARENA_WIDTH, CAR_DIST_BEACON_TO_FRONT, CAR_DIST_FRONT_TO_ULTRASONE_DIST, OBSTACLE_DETECTOR_MAX_ULTRASONE_DISTANCE, OBSTACLE_DETECTOR_MIN_DIST_BETWEEN_OBS, OBSTACLE_DETECTOR_MIN_ULTRASONE_DISTANCE, OBSTACLE_DETECTOR_ULTRASONE_BEAM_ANGLE};

use super::carmodel::CarModelDataFrame;

#[derive(Clone)]
pub enum UltrasoneSide {
    Left,
    Right
}

#[derive(Clone)]
struct RayRegion {
    vert1: (f64, f64),
    vert2: (f64, f64),
    vert3: (f64, f64),
}

impl RayRegion {
    fn new(ray_start: (f64, f64), dist: f64, orient: f64) -> RayRegion {
        RayRegion {
            vert1: ray_start,
            vert2: (ray_start.0 + dist * (orient + OBSTACLE_DETECTOR_ULTRASONE_BEAM_ANGLE).cos(), ray_start.1 + dist * (orient + OBSTACLE_DETECTOR_ULTRASONE_BEAM_ANGLE).sin()),
            vert3: (ray_start.0 + dist * (orient - OBSTACLE_DETECTOR_ULTRASONE_BEAM_ANGLE).cos(), ray_start.1 + dist * (orient - OBSTACLE_DETECTOR_ULTRASONE_BEAM_ANGLE).sin())
        }
    }

    fn point_is_in_region(&self, point: (f64, f64)) -> bool {
      let (px, py) = point;
      let (ax, ay) = self.vert1;
      let (bx, by) = self.vert2;
      let (cx, cy) = self.vert3;

      let w1 = (ax*(cy-ay)+(py-ay)*(cx-ax)-px*(cy-ay))/((by-ay)*(cx-ax)-(bx-ax)*(cy-ay));
      let w2 = (py-ay-w1*(by-ay))/(cy-ay);

      w1 >= 0.0 && w2 >= 0.0 && (w1 + w2 <= 1.0)
    }
}
// TODO use cone instead of rectangle for filtering wrong measurements with 23 degree beam angle
#[derive(Clone)]
struct ObstacleScanData {
    side: UltrasoneSide,
    scan_dist: f64,
    car_pos: (f64, f64),
    ultrasone_pos: (f64, f64),
    car_orient: f64,
    obstacle_pos: (f64, f64),
    ray_region: RayRegion
}

impl ObstacleScanData {
    fn new(side: UltrasoneSide, dist: u16, car_pos: (f64, f64), car_orient: f64) -> ObstacleScanData {
        let scan_dist = (dist as f64) / 100.0; // TODO incorporate measurement error offset if any
        
        let ultrasone_pos = match side {
            UltrasoneSide::Left => {
                (car_pos.0 + CAR_DIST_FRONT_TO_ULTRASONE_DIST * (car_orient + (PI / 2.0)).cos(),
                car_pos.1 + CAR_DIST_FRONT_TO_ULTRASONE_DIST * (car_orient + (PI / 2.0)).sin())
            },
            UltrasoneSide::Right => {
                (car_pos.0 + CAR_DIST_FRONT_TO_ULTRASONE_DIST * (car_orient - (PI / 2.0)).cos(),
                car_pos.1 + CAR_DIST_FRONT_TO_ULTRASONE_DIST * (car_orient - (PI / 2.0)).sin())
            }
        };

        let obstacle_pos = (ultrasone_pos.0 + ((scan_dist + CAR_DIST_BEACON_TO_FRONT) * car_orient.cos()),
            ultrasone_pos.1 + ((scan_dist + CAR_DIST_BEACON_TO_FRONT) * car_orient.sin()));


        ObstacleScanData {
            side,
            scan_dist,
            car_pos,
            ultrasone_pos,
            car_orient,
            obstacle_pos,
            ray_region: RayRegion::new(ultrasone_pos, scan_dist, car_orient)
        }
    }

    fn is_inside_grid(&self) -> bool {
        let (x, y) = self.obstacle_pos;

        if x < 0.0 || x > ARENA_WIDTH || y < 0.0 || y > ARENA_HEIGHT {
            false
        } else {
            true
        }
    }

    fn dist(&self, other: &ObstacleScanData) -> f64 {
        let (x1, y1) = self.obstacle_pos;
        let (x2, y2) = other.obstacle_pos;

        ((x2-x1).powi(2) + (y2-y1).powi(2)).sqrt()
    }
}

#[derive(Default)]
pub struct ObstacleDetector {
    obstacle_points: Vec<ObstacleScanData>
}

impl ObstacleDetector {
    pub fn predict_obstacle_positions(&self) -> Vec<(f64, f64)> {
        self.obstacle_points.iter().map(|ob| {ob.obstacle_pos}).collect()
    }

    pub fn set_ultrasone(&mut self, mut dist: u16, latest_frame: CarModelDataFrame, side: UltrasoneSide) {
        let data = ObstacleScanData::new(side, dist, latest_frame.position, latest_frame.orientation);
        
        if dist < OBSTACLE_DETECTOR_MIN_ULTRASONE_DISTANCE || dist > OBSTACLE_DETECTOR_MAX_ULTRASONE_DISTANCE {
            dist = u16::MAX;
        }

        self.obstacle_points.retain(|ob| {
            if data.dist(ob) <= OBSTACLE_DETECTOR_MIN_DIST_BETWEEN_OBS || data.ray_region.point_is_in_region(ob.obstacle_pos) {
                false
            } else {
                true
            }
        });

        if !data.is_inside_grid() {
            return;
        }

        self.obstacle_points.push(data);

    }
}