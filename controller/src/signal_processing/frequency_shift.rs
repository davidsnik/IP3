use std::f64::consts::PI;
use num_complex::Complex64;

pub fn frequency_shift(signal: &[Complex64], frequency_shift: f64, sample_rate: f64) -> Vec<Complex64> {

    let mut shifted_signal: Vec<Complex64> = Vec::with_capacity(signal.len());
    
    let time_diff = 1.0 / sample_rate;
    let complex_shift = Complex64::from_polar(1.0, 2.0 * PI * frequency_shift * time_diff);
    
    let mut accumulated_shift = Complex64::new(1.0, 0.0);

    for sample in signal {
        let new_sample = sample * accumulated_shift;
        shifted_signal.push(new_sample);
        accumulated_shift = accumulated_shift * complex_shift;
    }
    
    shifted_signal

}