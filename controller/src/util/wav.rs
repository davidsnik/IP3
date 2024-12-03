use hound::WavReader;
use crate::{constants::{MIC1_POS, MIC2_POS, MIC3_POS, MIC4_POS, MIC5_POS}, microphone::MicrophonesData};
use std::error::Error;
use std::path::Path;


pub fn samples_from_wav_file(file: &Path) -> Result<MicrophonesData, Box<dyn Error>> {
    let file = WavReader::open(file)?;
    let number_of_channels = file.spec().channels as usize;
    let sample_rate = file.spec().sample_rate;
    let samples = file.into_samples::<i16>();

    let mut split_channel_data: Vec<Vec<f64>>= vec![Vec::new(); number_of_channels];
    
    for (index, sample) in samples.enumerate() {
        let value = sample?;
        split_channel_data[index % number_of_channels].push(value as f64);
    }

    let mic_positions = vec![MIC1_POS, MIC2_POS, MIC3_POS, MIC4_POS, MIC5_POS];

    let microphones_data = MicrophonesData::new(split_channel_data, number_of_channels, sample_rate, mic_positions);

    Ok(microphones_data)
}


pub fn channel_to_wav_file(file: &Path, channel: &Vec<f64>, sample_rate: u32) -> Result<(), Box<dyn Error>> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(file, spec)?;
    for sample in channel {
        writer.write_sample((*sample) as i16)?;
    }
    writer.finalize()?;

    Ok(())
}

pub fn wav_file_to_channel(file: &Path) -> Result<(Vec<f64>, f64), Box<dyn Error>> {
    let reader = WavReader::open(file)?;

    let number_of_channels = reader.spec().channels as usize;
    if number_of_channels != 1 {
        return Err(format!("Expected 1 channel in .wav file but encountered: {} channels", number_of_channels).into())
    }

    let sample_rate = reader.spec().sample_rate as f64;

    let samples = reader.into_samples::<i16>();
    let mut channel = Vec::with_capacity(samples.len());
    for sample in samples {
        channel.push(sample? as f64);
    }

    Ok((channel, sample_rate))
}