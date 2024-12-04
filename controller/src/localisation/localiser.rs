use std::error::Error;
use std::ops::Mul;
use std::time::Instant;

use levenberg_marquardt::{LeastSquaresProblem, LevenbergMarquardt};
use nalgebra::{ComplexField, Matrix3x2, Matrix4x3, OMatrix, OVector, Owned, U2, U3, U4, Vector2, Vector3, Vector4};
use rustfft::FftPlanner;
use rustfft::num_complex::Complex;

use crate::localisation::location::Location;
use crate::microphone::MicrophonesData;
use crate::constants::{CAR_HEIGHT, MIC1_POS, MIC2_POS, MIC3_POS, MIC4_POS, MIC5_POS, LOCALISER_PADDING_ZEROS, SPEED_OF_SOUND_THROUGH_AIR};
use crate::util;
use crate::util::correlate::cross_correlate_signals;

// maybe add the previous location as a parameter in the future?
pub trait Localiser {
    fn solve(&self, microphones_data: &MicrophonesData) -> Location;
}

pub struct DeconvolutionLocaliser {
    reference_mic_data: MicrophonesData,
    previous_location: Location,
    precomputed_least_squares_result: OMatrix<f64, U3, U4>,
    a_matrix: OMatrix<f64, U4, U3>,
}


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
impl DeconvolutionLocaliser {
    pub fn new(reference_mic_data: MicrophonesData, initial_location: Option<Location>) -> Self {
        let initial_location = match initial_location {
            Some(location) => location,
            None => Location::from_x_y_and_error(1.0, 1.0, 1.0),
        };
        
        // Do some computation beforehand:
        let a_matrix: OMatrix<f64, U4, U3> = Matrix4x3::from_row_slice(&[
            MIC2_POS.0-MIC1_POS.0, MIC2_POS.1-MIC1_POS.1, MIC2_POS.2-MIC1_POS.2,
            MIC3_POS.0-MIC1_POS.0, MIC3_POS.1-MIC1_POS.1, MIC3_POS.2-MIC1_POS.2,
            MIC4_POS.0-MIC1_POS.0, MIC4_POS.1-MIC1_POS.1, MIC4_POS.2-MIC1_POS.2,
            MIC5_POS.0-MIC1_POS.0, MIC5_POS.1-MIC1_POS.1, MIC5_POS.2-MIC1_POS.2,
        ]);

        // Note that the usage of unwrap is warranted here, as I know for sure that this matrix is invertible
        let matrix_transpose_product = a_matrix.tr_mul(&a_matrix).try_inverse().unwrap();
        let precomputed_least_squares_result = matrix_transpose_product.mul(&a_matrix.transpose()).scale(0.5);
        
        Self {
            reference_mic_data,
            previous_location: initial_location,
            precomputed_least_squares_result,
            a_matrix,
        }
    }
}

impl Localiser for DeconvolutionLocaliser {
    fn solve(&self, microphones_data: &MicrophonesData) -> Location {
        
        // This method may support non-equal lengths in the future
        for data_vec in microphones_data.data.iter() {
            if data_vec.len() != self.reference_mic_data.data[0].len() {
                panic!("Please provide reference and microphone data where all channels have equal lengths!")
            }
        }
        if microphones_data.data.len() != 5 {
            panic!("Please provide 5 channels in the microphone data!")
        }
        
        let timer = Instant::now();

        let data = &microphones_data.data;

        // let mut index = 0;
        
        let output_length = self.reference_mic_data.data[0].len() + LOCALISER_PADDING_ZEROS;

        // let mut fft_planner = FftPlanner::new();
        // let fft = fft_planner.plan_fft_forward(output_length);
        // let ifft = fft_planner.plan_fft_inverse(output_length);
        // 
        // let zeros: Vec<f64> = vec![0.0; LOCALISER_PADDING_ZEROS];
        // 
        // let mut fft_reference_signal = self.reference_mic_data.data[0].iter()
        //     .chain(&zeros)
        //     .map(|&float| Complex::new(float, 0.0))
        //     .collect::<Vec<Complex<f64>>>();
        // 
        // fft.process(&mut fft_reference_signal);

        let mut channel_estimates_argmaxes = Vec::with_capacity(microphones_data.data.len());

        data.iter().for_each(|signal| {
            let correlation = cross_correlate_signals(signal, &data[0]);
        
            let correlation_argmax = correlation.iter()
                .enumerate()
                .max_by(|(_, x), (_, y)| x.total_cmp(y))
                .map(|(index, _)| index)
                .expect("Correlation of length 0 found!");
            
            channel_estimates_argmaxes.push(correlation_argmax);
            
            
        });
        
        // data.iter().for_each(|signal|{
        //     
        //     let mut fft_input_signal = signal.iter()
        //         .chain(&zeros)
        //         .map(|&float| Complex::new(float, 0.0))
        //         .collect::<Vec<Complex<f64>>>();
        // 
        //     fft.process(&mut fft_input_signal);
        // 
        //     let mut frequency_domain_division_result: Vec<Complex<f64>> = Vec::with_capacity(output_length);
        //     
        //     for i in 0..output_length{
        //         
        //         if fft_reference_signal[i].re == 0.0 && fft_reference_signal[i].im == 0.0 {
        //             let new_value = fft_input_signal[i] / 0.000001;
        //             frequency_domain_division_result.push(new_value);
        //         } else {
        //             let new_value = fft_input_signal[i] / fft_reference_signal[i];
        //             frequency_domain_division_result.push(new_value);
        //         }
        //     }
        //     
        //     ifft.process(&mut frequency_domain_division_result);
        // 
        //     let time_domain_channel_estimate = frequency_domain_division_result.iter()
        //         .map(|complex| complex.abs())
        //         .collect::<Vec<f64>>();
        //     
        //     // let filename = format!("../channel_estimate{}.png", index);
        //     // plot_vector(&output, &Path::new(&filename), "Channel Estimate", "Index [n]", "Magnitude");
        //     // 
        // 
        //     // let channel_estimate_max = time_domain_channel_estimate.iter()
        //     //     .max_by(|x, y| x.total_cmp(y)).expect("Correlation of length 0!").abs();
        //     // 
        //     // let mut channel_estimate_first_peak_arg: Option<usize> = None;
        //     // for (index, value) in time_domain_channel_estimate.iter().enumerate() {
        //     //     if value >= &(RELATIVE_DETECTION_THRESHOLD * channel_estimate_max) {
        //     //         channel_estimate_first_peak_arg = Some(index);
        //     //         break;
        //     //     }
        //     // }
        //     
        //     let channel_estimate_argmax = time_domain_channel_estimate.iter()
        //         .enumerate()
        //         .max_by(|(_, x), (_, y)| x.total_cmp(y))
        //         .map(|(index, _)| index)
        //         .expect("Correlation of length 0 found!");
        // 
        //     channel_estimates_argmaxes.push(channel_estimate_argmax);
        // 
        //     // index += 1;
        // 
        // });

        let mut mic_distances = Vector4::new(0.0, 0.0, 0.0, 0.0);
        
        for i in 1..channel_estimates_argmaxes.len() {
            let index_difference = channel_estimates_argmaxes[i] as f64 - channel_estimates_argmaxes[0] as f64;
            let distance = index_difference / (microphones_data.sample_rate as f64) * SPEED_OF_SOUND_THROUGH_AIR;
            mic_distances[i-1] = distance; // i-1 cannot exceed 4 here, as the function would have panic-ed at the start if that were the case
        }
        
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
        println!("Measured distances: {:?}", mic_distances);

        let c_vec = Vector4::from_row_slice(&[
            self.a_matrix.m11.powi(2) + self.a_matrix.m12.powi(2) + self.a_matrix.m13.powi(2) - mic_distances[0].powi(2),
            self.a_matrix.m21.powi(2) + self.a_matrix.m22.powi(2) + self.a_matrix.m23.powi(2) - mic_distances[1].powi(2),
            self.a_matrix.m31.powi(2) + self.a_matrix.m32.powi(2) + self.a_matrix.m33.powi(2) - mic_distances[2].powi(2),
            self.a_matrix.m41.powi(2) + self.a_matrix.m42.powi(2) + self.a_matrix.m43.powi(2) - mic_distances[3].powi(2)
        ]);

        let product1 = self.precomputed_least_squares_result * c_vec;
        let product2 = self.precomputed_least_squares_result * mic_distances.scale(-2.0);

        // Levenberg-Marquardt Non-linear Least Squares Solver
        struct LMNLLSSolver {
            constants: Vector3<f64>,
            coefficients: Vector3<f64>,
            parameters: Vector2<f64>,
        }

        impl LeastSquaresProblem<f64, U3, U2> for LMNLLSSolver {
            type ResidualStorage = Owned<f64, U3>;
            type JacobianStorage = Owned<f64, U3, U2>;
            type ParameterStorage = Owned<f64, U2>;

            fn set_params(&mut self, p: &OVector<f64, U2>) {
                self.parameters.copy_from(p);
            }

            fn params(&self) -> OVector<f64, U2> { self.parameters }

            fn residuals(&self) -> Option<Vector3<f64>> {
                let [x, y] = [self.parameters.x, self.parameters.y];

                let residual1 = self.constants[0] + self.coefficients[0] * (x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt() - x;
                let residual2 = self.constants[1] + self.coefficients[1] * (x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt() - y;
                let residual3 = self.constants[2] + self.coefficients[2] * (x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt() + CAR_HEIGHT;
                
                // println!("Residual1: {}", residual1);
                // println!("Residual2: {}", residual2);
                // println!("Residual3: {}", residual3);

                let residual_vector = Vector3::new(residual1, residual2, residual3);

                Some(residual_vector)
            }

            fn jacobian(&self) -> Option<Matrix3x2<f64>> {
                let [x, y] = [self.parameters.x, self.parameters.y];

                let d1_x = self.coefficients[0] * (x / ((x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt())) - 1.0;
                let d1_y = self.coefficients[0] * (y / ((x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt()));

                let d2_x = self.coefficients[1] * (x / ((x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt()));
                let d2_y = self.coefficients[1] * (y / ((x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt())) - 1.0;

                let d3_x = self.coefficients[2] * (x / ((x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt()));
                let d3_y = self.coefficients[2] * (y / ((x.powi(2) + y.powi(2) + CAR_HEIGHT.powi(2)).sqrt()));

                Some(Matrix3x2::new(
                    d1_x, d1_y,
                    d2_x, d2_y,
                    d3_x, d3_y,
                ))
            }
        }

        let problem = LMNLLSSolver {
            constants: product1,
            coefficients: product2,
            parameters: Vector2::new(self.previous_location.position.0, self.previous_location.position.1),
        };

        let (result, report) = LevenbergMarquardt::new().minimize(problem);

        println!("----------------SOLVED----------------");
        println!("|          Iterations: {:0>3}           |", report.number_of_evaluations);
        println!("|            Error: {:.2}             |", report.objective_function);
        println!("|    Coordinates: x: {:.2}, y:{:.2}    |", result.parameters.x, result.parameters.y);
        println!("--------------------------------------");

        println!("Time elapsed: {:?}", timer.elapsed());

        Location::from_x_y_and_error(result.parameters.x, result.parameters.y, report.objective_function)
    }
}