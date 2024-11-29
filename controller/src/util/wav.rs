use hound::WavReader;
use crate::{constants::{MIC1_POS, MIC2_POS, MIC3_POS, MIC4_POS, MIC5_POS}, microphone::MicrophonesData};
use std::error::Error;
use std::path::Path;


pub fn samples_from_wav_file(file: &Path) -> Result<MicrophonesData, Box<dyn Error>> {
    let file = WavReader::open(file)?;
    let number_of_channels = file.spec().channels as usize;
    let sample_rate = file.spec().sample_rate;
    let samples = file.into_samples::<i32>();

    let mut split_channel_data: Vec<Vec<f64>>= vec![Vec::new(); number_of_channels];
    
    for (index, sample) in samples.enumerate() {
        let value = sample.expect("ERROR");
        split_channel_data[index % number_of_channels].push(value as f64);
    }

    let mic_positions = vec![MIC1_POS, MIC2_POS, MIC3_POS, MIC4_POS, MIC5_POS];

    let microphones_data = MicrophonesData::new(split_channel_data, number_of_channels, sample_rate, mic_positions);

    Ok(microphones_data)
}