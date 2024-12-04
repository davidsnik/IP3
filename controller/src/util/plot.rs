use std::error::Error;
use plotters::prelude::*;
use std::path::Path;

pub fn plot_vector(input_vector: &[f64], output_path: &Path, title: &str, x_label: &str, y_label: &str, sample_freq: Option<f64>) -> Result<(), Box<dyn Error>> {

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
        .build_cartesian_2d(0.0..(if let Some(sample_freq) = sample_freq {(input_vector.len() as f64)/(sample_freq)} else {input_vector.len() as f64}), *minimum_value..*maximum_value)?;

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
        .map(|(x, &y)| (if let Some(sample_freq) = sample_freq {(x as f64)/sample_freq} else {x as f64}, y))
        .collect();
    
    chart
        .draw_series(LineSeries::new(
            points,
            &RED,
        ))?;
    root.present()?;

    Ok(())
}