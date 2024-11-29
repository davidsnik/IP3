#[derive(Clone, Debug)]
pub struct MicrophonesData {
    pub data: Vec<Vec<f64>>,
    pub number_of_channels: usize,
    pub sample_rate: u32,
    pub microphone_locations: Vec<(f64, f64, f64)>,
}

impl MicrophonesData {
    pub fn new(data: Vec<Vec<f64>>, number_of_channels: usize, sample_rate: u32, microphone_locations: Vec<(f64, f64, f64)>) -> Self {
        Self {
            data,
            number_of_channels,
            sample_rate,
            microphone_locations,
        }
    }
}