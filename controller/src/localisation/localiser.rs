use std::time::Instant;
use nalgebra::{Matrix3x4, Matrix4x3, Vector4};
use crate::localisation::location::Location;
use crate::constants::{FREQUENCY_DENSITY, MAXIMUM_FREQUENCY, MINIMUM_FREQUENCY, SPEED_OF_SOUND_THROUGH_AIR};
use crate::localisation::least_squares::{compute_least_squares_solution, solver_precomputations};
use crate::localisation::lma::lma_solver;
use crate::microphone::MicrophonesData;
use crate::signal_processing::ambiguity::AmbiguityFunction;
use crate::signal_processing::correlate::cross_correlate_signals;

// maybe add the previous location as a parameter in the future?
pub trait Localiser {
    fn new(initial_location: Option<Location>) -> Self;
    async fn solve(&mut self, microphones_data: &MicrophonesData) -> Location;
}
pub struct CorrelationStaticRefLocaliser {
    previous_location: Location,
    precomputed_least_squares_result: Matrix3x4<f64>,
    a_matrix: Matrix4x3<f64>,
}


impl Localiser for CorrelationStaticRefLocaliser {
    fn new(initial_location: Option<Location>) -> Self {
        let initial_location = initial_location.unwrap_or_else(|| Location::from_x_y_and_error(1.0, 1.0, 1.0));

        // Do some computations beforehand:
        let (a_matrix, precomputed_least_squares_result) = solver_precomputations();

        Self {
            previous_location: initial_location,
            precomputed_least_squares_result,
            a_matrix,
        }
    }
    async fn solve(&mut self, microphones_data: &MicrophonesData) -> Location {

        // This method may support non-equal lengths in the future
        assert_eq!(microphones_data.data.len(), 5);
        microphones_data.data.iter().skip(1).for_each(|data| assert_eq!(microphones_data.data[0].len(), data.len()));

        let input_signals = &microphones_data.data;

        let shift = input_signals[0].len() - 1;

        let mut channel_estimates_argmaxes = Vec::with_capacity(input_signals.len() - 1);

        input_signals.iter().skip(1).for_each(|signal| {
            let correlation = cross_correlate_signals(signal, &input_signals[0]);

            let correlation_argmax = correlation.iter()
                .enumerate()
                .max_by(|(_, x), (_, y)| x.total_cmp(y))
                .map(|(index, _)| index)
                .expect("Correlation of length 0 found!");

            channel_estimates_argmaxes.push(correlation_argmax as f64 - shift as f64);

        });

        let mut mic_distances = Vector4::new(0.0, 0.0, 0.0, 0.0);

        for i in 0..channel_estimates_argmaxes.len() {
            let distance = channel_estimates_argmaxes[i] / (microphones_data.sample_rate as f64) * SPEED_OF_SOUND_THROUGH_AIR;
            mic_distances[i] = distance; // i-1 cannot exceed 4 here, as the function would have panic-ed at the start if that were the case
        }

        let (constants, coefficients) = compute_least_squares_solution(&self.a_matrix, &self.precomputed_least_squares_result, &mic_distances);

        let (x, y, err) = lma_solver(constants, coefficients, self.previous_location.position);

        println!("Static ref correlation:");
        println!("x: {}, y: {}, err: {}", x, y, err);

        let location = Location::from_x_y_and_error(x, y, err);
        self.previous_location = location.clone();

        location
    }
}

pub struct CorrelationPairwiseLocaliser {
    previous_location: Location,
    precomputed_least_squares_result: Matrix3x4<f64>,
    a_matrix: Matrix4x3<f64>,
}

impl Localiser for CorrelationPairwiseLocaliser {

    fn new(initial_location: Option<Location>) -> Self {
        let initial_location = initial_location.unwrap_or_else(|| Location::from_x_y_and_error(1.0, 1.0, 1.0));

        // Do some computations beforehand:
        let (a_matrix, precomputed_least_squares_result) = solver_precomputations();

        Self {
            previous_location: initial_location,
            precomputed_least_squares_result,
            a_matrix,
        }
    }

    async fn solve(&mut self, microphones_data: &MicrophonesData) -> Location {

        // This method may support non-equal lengths in the future
        assert_eq!(microphones_data.data.len(), 5);
        microphones_data.data.iter().skip(1).for_each(|data| assert_eq!(microphones_data.data[0].len(), data.len()));

        let input_signals = &microphones_data.data;

        let shift = input_signals[0].len() - 1;

        let mut index_differences: Vec<f64> = Vec::with_capacity(input_signals.len() - 1);

        input_signals.windows(2).for_each(|signals| {
            let correlation = cross_correlate_signals(&signals[1], &signals[0]);

            let correlation_argmax = correlation.iter()
                .enumerate()
                .max_by(|(_, x), (_, y)| x.total_cmp(y))
                .map(|(index, _)| index)
                .expect("Correlation of length 0 found!");

            index_differences.push(correlation_argmax as f64 - shift as f64);

        });

        let mut mic_distances = Vector4::new(0.0, 0.0, 0.0, 0.0);

        let mut index_difference: f64 = 0.0;

        for i in 0..index_differences.len() {

            index_difference += index_differences[i];

            let distance = index_difference / (microphones_data.sample_rate as f64) * SPEED_OF_SOUND_THROUGH_AIR;
            mic_distances[i] = distance;
        }

        let (constants, coefficients) = compute_least_squares_solution(&self.a_matrix, &self.precomputed_least_squares_result, &mic_distances);

        let (x, y, err) = lma_solver(constants, coefficients, self.previous_location.position);

        println!("Pairwise correlation:");
        println!("x: {}, y: {}, err: {}", x, y, err);

        let location = Location::from_x_y_and_error(x, y, err);
        self.previous_location = location.clone();

        location
    }
}

pub struct CorrelationDynamicRefLocaliser {
    previous_location: Location,
    precomputed_least_squares_result: Matrix3x4<f64>,
    a_matrix: Matrix4x3<f64>,
}

impl Localiser for CorrelationDynamicRefLocaliser {

    fn new(initial_location: Option<Location>) -> Self {
        let initial_location = initial_location.unwrap_or_else(|| Location::from_x_y_and_error(1.0, 1.0, 1.0));

        // Do some computations beforehand:
        let (a_matrix, precomputed_least_squares_result) = solver_precomputations();

        Self {
            previous_location: initial_location,
            precomputed_least_squares_result,
            a_matrix,
        }
    }

    async fn solve(&mut self, microphones_data: &MicrophonesData) -> Location {

        // This method may support non-equal lengths in the future
        assert_eq!(microphones_data.data.len(), 5);
        microphones_data.data.iter().skip(1).for_each(|data| assert_eq!(microphones_data.data[0].len(), data.len()));

        let mut estimates: [(f64, f64, f64); 5] = [(0.0, 0.0, 0.0); 5];

        for reference_index in 0..5 {
            let input_signals = &microphones_data.data;

            let shift = (input_signals[0].len() - 1) as f64;

            let mut channel_estimates_argmaxes = Vec::with_capacity(input_signals.len());

            input_signals.iter().enumerate().for_each(|(i, signal)| {
                if i != reference_index {
                    let correlation = cross_correlate_signals(signal, &input_signals[reference_index]);

                    let correlation_argmax = correlation.iter()
                        .enumerate()
                        .max_by(|(_, x), (_, y)| x.total_cmp(y))
                        .map(|(index, _)| index)
                        .expect("Correlation of length 0 found!");

                    channel_estimates_argmaxes.push(correlation_argmax as f64 - shift);
                } else {
                    channel_estimates_argmaxes.push(0.0);
                }
            });

            let mut mic_distances = Vector4::new(0.0, 0.0, 0.0, 0.0);

            for i in 1..channel_estimates_argmaxes.len() {
                let mut index_difference = 0.0;

                if i == reference_index {
                    index_difference = -channel_estimates_argmaxes[0];
                } else {
                    index_difference = channel_estimates_argmaxes[i] - channel_estimates_argmaxes[0];
                }

                let distance = index_difference / (microphones_data.sample_rate as f64) * SPEED_OF_SOUND_THROUGH_AIR;
                mic_distances[i - 1] = distance;
            }

            let (constants, coefficients) = compute_least_squares_solution(&self.a_matrix, &self.precomputed_least_squares_result, &mic_distances);

            let res = lma_solver(constants, coefficients, self.previous_location.position);

            estimates[reference_index] = res;

        }

        let mut best_error = estimates[0].2;
        let mut best_index = 0;
        // println!("Dynamic ref correlation:");
        // println!("1. x: {}, y: {}, err: {}", estimates[0].0, estimates[0].1, estimates[0].2);

        for (i, estimate) in estimates.iter().enumerate().skip(1) {
            // println!("{}. x: {}, y: {}, err: {}", i+1, estimate.0, estimate.1, estimate.2);
            if estimate.2 < best_error {
                best_error = estimate.2;
                best_index = i;
            }
        }

        // println!("Best: x: {}, y: {}, err: {}", estimates[best_index].0, estimates[best_index].1, estimates[best_index].2);

        let location = Location::from_x_y_and_error(estimates[best_index].0, estimates[best_index].1, estimates[best_index].2);
        self.previous_location = location.clone();
        println!("{:?}", location);

        location
    }
}

pub struct AmbiguityDynamicRefLocaliser {
    previous_location: Location,
    precomputed_least_squares_result: Matrix3x4<f64>,
    a_matrix: Matrix4x3<f64>,
}

impl Localiser for AmbiguityDynamicRefLocaliser {
    fn new(initial_location: Option<Location>) -> Self {
        let initial_location = initial_location.unwrap_or_else(|| Location::from_x_y_and_error(1.0, 1.0, 1.0));

        // Do some computations beforehand:
        let (a_matrix, precomputed_least_squares_result) = solver_precomputations();

        Self {
            previous_location: initial_location,
            precomputed_least_squares_result,
            a_matrix,
        }
    }

    async fn solve(&mut self, microphones_data: &MicrophonesData) -> Location {

        let start_instant = Instant::now();

        // This method may support non-equal lengths in the future
        assert_eq!(microphones_data.data.len(), 5);
        microphones_data.data.iter().skip(1).for_each(|data| assert_eq!(microphones_data.data[0].len(), data.len()));

        let mut estimates: [(f64, f64, f64); 5] = [(0.0, 0.0, 0.0); 5];

        let ambiguity_finder = AmbiguityFunction::new(MINIMUM_FREQUENCY, MAXIMUM_FREQUENCY, FREQUENCY_DENSITY);

        for reference_index in 0..5 {
            let input_signals = &microphones_data.data;

            let shift = (input_signals[0].len() - 1) as f64;

            let mut channel_estimates_argmaxes = Vec::with_capacity(input_signals.len());

            for (i, signal) in input_signals.iter().enumerate() {

            // input_signals.iter().enumerate().for_each(async |(i, signal)| {
                if i != reference_index {

                    let (argmax, frequency_shift) = ambiguity_finder.find_peak(signal, &input_signals[reference_index]).await;

                    // println!("Frequency shift: {}", frequency_shift);

                    channel_estimates_argmaxes.push(argmax as f64 - shift);

                } else {
                    channel_estimates_argmaxes.push(0.0);
                }
            }

            let mut mic_distances = Vector4::new(0.0, 0.0, 0.0, 0.0);

            for i in 1..channel_estimates_argmaxes.len() {
                let mut index_difference = 0.0;

                if i == reference_index {
                    index_difference = -channel_estimates_argmaxes[0];
                } else {
                    index_difference = channel_estimates_argmaxes[i] - channel_estimates_argmaxes[0];
                }

                let distance = index_difference / (microphones_data.sample_rate as f64) * SPEED_OF_SOUND_THROUGH_AIR;
                mic_distances[i - 1] = distance;
            }

            let (constants, coefficients) = compute_least_squares_solution(&self.a_matrix, &self.precomputed_least_squares_result, &mic_distances);

            let res = lma_solver(constants, coefficients, self.previous_location.position);

            estimates[reference_index] = res;

        }

        let mut best_error = estimates[0].2;
        let mut best_index = 0;
        // println!("Dynamic ref ambiguity:");
        // println!("1. x: {}, y: {}, err: {}", estimates[0].0, estimates[0].1, estimates[0].2);

        for (i, estimate) in estimates.iter().enumerate().skip(1) {
            // println!("{}. x: {}, y: {}, err: {}", i+1, estimate.0, estimate.1, estimate.2);
            if estimate.2 < best_error {
                best_error = estimate.2;
                best_index = i;
            }
        }

        // println!("Best: x: {}, y: {}, err: {}", estimates[best_index].0, estimates[best_index].1, estimates[best_index].2);

        let location = Location::from_x_y_and_error(estimates[best_index].0, estimates[best_index].1, estimates[best_index].2);
        self.previous_location = location.clone();

        println!("Completed in: {:?}", Instant::now() - start_instant);
        println!("{:?}", location);
        location
    }
}





//---------------------------------------------------
// Some unused code that may be useful in the future:
//---------------------------------------------------

// let target_x = 0.82;
// let target_y = 3.99;
// let target_z = 0.25;
// 
// let actual_distances_differences = vec![
//     distance_difference(0.0, 4.6, 0.5, target_x, target_y, target_z),
//     distance_difference(4.6, 4.6, 0.5, target_x, target_y, target_z),
//     distance_difference(4.6, 0.0, 0.5, target_x, target_y, target_z),
//     distance_difference(0.0, 2.3, 0.8, target_x, target_y, target_z),
// ];
// // let distances = vec![
// //     distance(0.0, 0.0, 0.5, target_x, target_y, target_z),
// //     distance(0.0, 4.6, 0.5, target_x, target_y, target_z),
// //     distance(4.6, 4.6, 0.5, target_x, target_y, target_z),
// //     distance(4.6, 0.0, 0.5, target_x, target_y, target_z),
// //     distance(0.0, 2.3, 0.8, target_x, target_y, target_z),
// // ];
// //
// println!("Actual distances: {:?}", actual_distances_differences);
//println!("Measured distances: {:?}", mic_distances);

// let filename = format!("../channel_estimate{}.png", index);
// plot_vector(&output, &Path::new(&filename), "Channel Estimate", "Index [n]", "Magnitude");
// 

// let channel_estimate_max = time_domain_channel_estimate.iter()
//     .max_by(|x, y| x.total_cmp(y)).expect("Correlation of length 0!").abs();
// 
// let mut channel_estimate_first_peak_arg: Option<usize> = None;
// for (index, value) in time_domain_channel_estimate.iter().enumerate() {
//     if value >= &(RELATIVE_DETECTION_THRESHOLD * channel_estimate_max) {
//         channel_estimate_first_peak_arg = Some(index);
//         break;
//     }
// }

// fn distance_difference(x_node: f64, y_node: f64, z_node: f64, x_target: f64, y_target: f64, z_target: f64) -> f64{
//     let x_ref = 0.0;
//     let y_ref = 0.0;
//     let z_ref = 0.5;
//     let ref_distance = ((x_target-x_ref).powi(2) + (y_target-y_ref).powi(2) + (z_target-z_ref).powi(2)).sqrt();
//     let node_distance = ((x_target-x_node).powi(2) + (y_target-y_node).powi(2) + (z_target-z_node).powi(2)).sqrt();
// 
//     node_distance-ref_distance
// }

// fn distance(x_node: f64, y_node: f64, z_node: f64, x_target: f64, y_target: f64, z_target: f64) -> f64{
//     let node_distance = ((x_target-x_node).powi(2) + (y_target-y_node).powi(2) + (z_target-z_node).powi(2)).sqrt();
//     node_distance
// }


// pub struct DeconvolutionLocaliser {
//     reference_mic_data: MicrophonesData,
//     previous_location: Location,
//     precomputed_least_squares_result: Matrix3x4<f64>,
//     a_matrix: Matrix4x3<f64>,
// }


// 
// impl Localiser for DeconvolutionLocaliser {
// 
//     fn new(reference_mic_data: Option<MicrophonesData>, initial_location: Option<Location>) -> Self {
//         let initial_location = initial_location.unwrap_or_else(|| Location::from_x_y_and_error(1.0, 1.0, 1.0));
// 
//         let reference_mic_data = reference_mic_data.expect("The deconvolution localiser needs reference data!");
// 
//         // Do some computations beforehand:
//         let (a_matrix, precomputed_least_squares_result) = solver_precomputations();
// 
//         Self {
//             reference_mic_data,
//             previous_location: initial_location,
//             precomputed_least_squares_result,
//             a_matrix,
//         }
//     }
//     
//     fn solve(&self, microphones_data: &MicrophonesData) -> Location {
// 
//         // This method may support non-equal lengths in the future
//         
//         // Perform the checks, but only in debug mode
//         assert_eq!(microphones_data.data.len(), 5);
//         microphones_data.data.iter().for_each(|data| assert_eq!(self.reference_mic_data.data[0].len(), data.len()));
// 
//         
//         let input_signals = &microphones_data.data;
// 
//         let output_length = self.reference_mic_data.data[0].len() + LOCALISER_PADDING_ZEROS;
// 
//         let mut fft_planner = FftPlanner::new();
//         let fft = fft_planner.plan_fft_forward(output_length);
//         let ifft = fft_planner.plan_fft_inverse(output_length);
//         
//         let zeros: Vec<f64> = vec![0.0; LOCALISER_PADDING_ZEROS];
//         
//         let mut fft_reference_signal = self.reference_mic_data.data[0].iter()
//             .chain(&zeros)
//             .map(|&float| Complex::new(float, 0.0))
//             .collect::<Vec<Complex<f64>>>();
//         
//         fft.process(&mut fft_reference_signal);
// 
//         let mut channel_estimates_argmaxes = Vec::with_capacity(microphones_data.data.len());
// 
//         input_signals.iter().for_each(|signal|{
//             
//             let mut fft_input_signal = signal.iter()
//                 .chain(&zeros)
//                 .map(|&float| Complex::new(float, 0.0))
//                 .collect::<Vec<Complex<f64>>>();
//         
//             fft.process(&mut fft_input_signal);
//         
//             let mut frequency_domain_division_result: Vec<Complex<f64>> = Vec::with_capacity(output_length);
//             
//             for i in 0..output_length{
//                 
//                 if fft_reference_signal[i].re == 0.0 && fft_reference_signal[i].im == 0.0 {
//                     let new_value = fft_input_signal[i] / 0.000001;
//                     frequency_domain_division_result.push(new_value);
//                 } else {
//                     let new_value = fft_input_signal[i] / fft_reference_signal[i];
//                     frequency_domain_division_result.push(new_value);
//                 }
//             }
//             
//             ifft.process(&mut frequency_domain_division_result);
//         
//             let time_domain_channel_estimate = frequency_domain_division_result.iter()
//                 .map(|complex| complex.abs())
//                 .collect::<Vec<f64>>();
//             
//             let channel_estimate_argmax = time_domain_channel_estimate.iter()
//                 .enumerate()
//                 .max_by(|(_, x), (_, y)| x.total_cmp(y))
//                 .map(|(index, _)| index)
//                 .expect("Correlation of length 0 found!");
//         
//             channel_estimates_argmaxes.push(channel_estimate_argmax);
//         
//         });
// 
//         let mut mic_distances = Vector4::new(0.0, 0.0, 0.0, 0.0);
// 
//         for i in 1..channel_estimates_argmaxes.len() {
//             let index_difference = channel_estimates_argmaxes[i] as f64 - channel_estimates_argmaxes[0] as f64;
//             let distance = index_difference / (microphones_data.sample_rate as f64) * SPEED_OF_SOUND_THROUGH_AIR;
//             mic_distances[i-1] = distance; // i-1 cannot exceed 4 here, as the function would have panic-ed at the start if that were the case
//         }
//         
//         let (constants, coefficients) = compute_least_squares_solution(&self.a_matrix, &self.precomputed_least_squares_result, &mic_distances);
//         
//         let location = lma_solver(constants, coefficients, self.previous_location.position);
//         
//         location
//     }
// }