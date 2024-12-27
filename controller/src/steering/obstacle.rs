use tokio::time::Instant;


use super::carmodel::CarModelDataFrame;



#[derive(Default)]
pub struct ObstacleDetector {
    
}


impl ObstacleDetector {
    pub fn predict_obstacle_positions(&self) -> Option<Vec<(f64, f64)>> {
        // TODO
        None
    }

    pub fn set_ultrasone_right(&mut self, dist: u16, latest_frame: CarModelDataFrame) {
        // TODO
    }

    pub fn set_ultrasone_left(&mut self, dist: u16, latest_frame: CarModelDataFrame) {
        // TODO
    }
}