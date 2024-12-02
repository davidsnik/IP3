use rustfft::FftPlanner;
use rustfft::num_complex::{Complex, ComplexFloat};


// TODO optimize if needed
pub fn filter_around_freq_in_place(mut signal: Vec<f64>, sample_freq: f64, filter_freq_center: f64, filter_freq_width: f64) -> Vec<f64> {
    let start_n = ((signal.len() as f64) * ((filter_freq_center - (filter_freq_width/2.0)) / sample_freq as f64)) as usize;
    let end_n = ((signal.len() as f64) * ((filter_freq_center + (filter_freq_width/2.0)) / sample_freq as f64)) as usize;

    let mut signal = signal.into_iter()
        .map(|float| Complex::new(float, 0.0))
        .collect::<Vec<Complex<f64>>>();
    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(signal.len());
    let ifft = planner.plan_fft_inverse(signal.len());

    fft.process(&mut signal);

    signal.iter_mut()
        .enumerate()
        .for_each(|(index, value)| {
            if index < start_n || index > end_n {
                value.im = 0.0;
                value.re = 0.0;
            }
    });

    ifft.process(&mut signal);

    return signal.into_iter().map(|z| z.abs()).collect();
}