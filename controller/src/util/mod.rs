use std::error::Error;
use std::path::Path;

use hound::WavReader;
use plotters::prelude::*;

use crate::signals_processing::microphone::MicrophonesData;
use crate::constants::{MIC1_POS, MIC2_POS, MIC3_POS, MIC4_POS, MIC5_POS};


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

pub fn plot_vector(input_vector: &[f64], output_path: &Path, title: &str, x_label: &str, y_label: &str) -> Result<(), Box<dyn Error>> {

    let root = BitMapBackend::new(output_path, (1920, 1080)).into_drawing_area();
    root.fill(&WHITE)?;

    let minimum_value = input_vector.iter().min_by(|x, y| x.partial_cmp(y).expect("Could not order items")).expect("Unable to find minimum value");
    let maximum_value = input_vector.iter().max_by(|x, y| x.partial_cmp(y).expect("Could not order items")).expect("Unable to find maximum value");

    let mut chart = ChartBuilder::on(&root)
        // .caption("Vector plot", ("sans-serif", 50).into_font())
        .margin(40)
        .x_label_area_size(80)
        .y_label_area_size(80)
        .caption(title, ("sans-serif", 50))
        .build_cartesian_2d(0.0..(input_vector.len() as f64), *minimum_value..*maximum_value)?;

    chart.configure_mesh()
        .x_desc(x_label)
        .y_desc(y_label)
        .axis_desc_style(("sans-serif", 30))
        .x_label_style(("sans-serif", 30))
        .y_label_style(("sans-serif", 30))
        .y_label_formatter(&|x| format!("{:e}", x))
        .draw()?;

    let points: Vec<(f64, f64)> = input_vector.iter()
        .enumerate()
        .map(|(x, &y)| (x as f64, y))
        .collect();
    
    chart
        .draw_series(LineSeries::new(
            points,
            &RED,
        ))?;
    root.present()?;

    Ok(())
}