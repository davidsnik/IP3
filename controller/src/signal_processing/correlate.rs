use num_complex::Complex64;
use rustfft::{FftPlanner, num_complex::Complex};

pub fn cross_correlate_signals(signal_one: &[f64], signal_two: &[f64]) -> Vec<f64> {

    let mut planner = FftPlanner::new();

    let signal_one_len = signal_one.len();
    let signal_two_len = signal_two.len();

    if signal_one_len != signal_two_len {
        panic!("Incorrect dimensions!")
    } else if signal_one_len == 0 {
        panic!("Dimension of both arrays are zero!")
    }

    let output_length = signal_one_len + signal_two_len - 1;

    let mut fft_input_signal_1 = signal_one.iter()
        .map(|&float| Complex::new(float, 0.0))
        .collect::<Vec<Complex<f64>>>();
    let mut fft_input_signal_2 = signal_two.iter()
        .map(|&float| Complex::new(float, 0.0))
        .collect::<Vec<Complex<f64>>>();

    fft_input_signal_1.append(&mut vec![Complex::new(0.0, 0.0); output_length - signal_one_len]);
    fft_input_signal_2.append(&mut vec![Complex::new(0.0, 0.0); output_length - signal_two_len]);

    // Note that the signal_one_len and signal_two_len are incorrect from here on; namely, they indicate the original lengths!

    let fft = planner.plan_fft_forward(output_length);

    fft.process(&mut fft_input_signal_1);
    fft.process(&mut fft_input_signal_2);

    //  
    //  let sample_frequency = 44100;
    //  let start_n = (output_length as f64 * (5000.0 / sample_frequency as f64)) as usize;
    //  let end_n = (output_length as f64 * (10000.0 / sample_frequency as f64)) as usize;
    //  
    //  println!("start: {}; end: {}", start_n, end_n);
    //  
    //  fft_input_signal_1.iter_mut()
    //      .enumerate()
    //      .for_each(|(index, value)| {
    //          if index < start_n || index > end_n {
    //              value.im = 0.0;
    //              value.re = 0.0;
    //          }
    // });
    // 
    //  fft_input_signal_2.iter_mut()
    //      .enumerate()
    //      .for_each(|(index, value)| {
    //          if index < start_n || index > end_n {
    //              value.im = 0.0;
    //              value.re = 0.0;
    //          }
    //  });

    let mut frequency_domain_product: Vec<Complex<f64>> = vec![];

    for i in 0..output_length{
        let new_value = fft_input_signal_1[i] * fft_input_signal_2[i].conj();
        frequency_domain_product.push(new_value);
    }

    let ifft = planner.plan_fft_inverse(output_length);

    ifft.process(&mut frequency_domain_product);

    let mut output = frequency_domain_product.iter()
        .map(|complex| complex.re / (output_length as f64))
        .collect::<Vec<f64>>();

    output.rotate_right(signal_one_len - 1);

    output

}


// this function takes both as complex vectors and
pub fn cross_correlate_signals_complex_signal_two_precomp(signal_one: &Vec<Complex64>, signal_two: &Vec<Complex64>, planner: &mut FftPlanner<f64>) -> Vec<f64> {

    let signal_one_len = signal_one.len();
    let signal_two_len = signal_two.len();

    assert_eq!(signal_two_len, 2 * signal_one_len - 1);

    // if signal_one_len != signal_two_len {
    //     panic!("Incorrect dimensions!")
    // } else if signal_one_len == 0 {
    //     panic!("Dimension of both arrays are zero!")
    // }

    let output_length = signal_one_len * 2 - 1;

    let mut fft_input_signal_1 = signal_one.clone();
    // let fft_input_signal_2 = signal_two.to_vec();

    fft_input_signal_1.append(&mut vec![Complex::new(0.0, 0.0); output_length - signal_one_len]);
    // fft_input_signal_2.append(&mut vec![Complex::new(0.0, 0.0); output_length - signal_two_len]);

    // Note that the signal_one_len and signal_two_len are incorrect from here on; namely, they indicate the original lengths!

    let fft = planner.plan_fft_forward(output_length);

    fft.process(&mut fft_input_signal_1);
    // fft.process(&mut fft_input_signal_2);

    let mut frequency_domain_product: Vec<Complex<f64>> = vec![];

    for i in 0..output_length{
        let new_value = fft_input_signal_1[i] * signal_two[i];
        frequency_domain_product.push(new_value);
    }

    let ifft = planner.plan_fft_inverse(output_length);

    ifft.process(&mut frequency_domain_product);

    let mut output = frequency_domain_product.iter()
        .map(|complex| complex.re / (output_length as f64))
        .collect::<Vec<f64>>();

    output.rotate_right(signal_one_len - 1);

    output

}