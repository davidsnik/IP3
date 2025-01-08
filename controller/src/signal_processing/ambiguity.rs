use std::future::Future;
use std::sync::Arc;
use std::task::Poll;
use tokio::sync::oneshot::{Receiver, Sender};
use num_complex::{Complex, Complex64, ComplexFloat};
use rustfft::FftPlanner;
use tokio::runtime::Runtime;
use tokio::task;
use tokio::task::{JoinHandle, JoinSet};
use crate::constants::MICROPHONE_SAMPLE_FREQ;
use crate::signal_processing::frequency_shift::frequency_shift;

pub struct AmbiguityFunction {
    frequencies: Vec<f64>,
}

impl AmbiguityFunction {
    pub fn new(minimum_frequency: f64, maximum_frequency: f64, frequency_density: usize) -> Self {

        assert!(frequency_density > 1);

        let frequency_step = (maximum_frequency - minimum_frequency) / (frequency_density - 1) as f64;
        let mut frequencies = vec![];

        let mut frequency = minimum_frequency;

        for _ in 0..frequency_density {
            frequencies.push(frequency);
            frequency += frequency_step;
        }
        // println!("freq: {:?}", frequencies);
        Self {
            frequencies
        }
    }

    pub fn find_peak(&self, signal_one: &[f64], signal_two: &[f64], tokio_runtime: &Runtime) -> (usize, f64){ // index and frequency shift

        // let mut cross_ambiguity_surface: Vec<Vec<f64>> = vec![Vec::with_capacity(signal_one.len()); self.frequencies.len()];
        let mut fft_planner: FftPlanner<f64> = FftPlanner::new();

        let complex_signal_one = signal_one.iter()
            .map(|&float| Complex64::new(float, 0.0))
            .collect::<Vec<Complex64>>();

        let mut complex_signal_two = signal_two.iter()
            .map(|&float| Complex64::new(float, 0.0))
            .collect::<Vec<Complex64>>();

        let signal_one_len = signal_one.len();
        let output_length = complex_signal_one.len() * 2 - 1;

        // do this outside of the loop, to avoid unnecessary computations
        complex_signal_two.append(&mut vec![Complex::new(0.0, 0.0); output_length - complex_signal_two.len()]);
        let fft = fft_planner.plan_fft_forward(output_length);
        fft.process(&mut complex_signal_two);
        complex_signal_two = complex_signal_two.iter().map(|val| val.conj()).collect();

        let mut max = 0.0;
        let mut freq_shift_of_max = 0.0;
        let mut argmax: usize = 0;

        let mut join_set = JoinSet::new();

        let complex_signal_one_arc: Arc<Vec<Complex64>> = Arc::from(complex_signal_one);
        let complex_signal_two_arc: Arc<Vec<Complex64>> = Arc::from(complex_signal_two);
        let (tx, rx): (Sender<(usize, f64)>, Receiver<(usize, f64)>) = tokio::sync::oneshot::channel();
        let frequencies = self.frequencies.clone();

        tokio_runtime.spawn(async move {
            for frequency in frequencies {
                let complex_signal_one = complex_signal_one_arc.clone();
                let complex_signal_two = complex_signal_two_arc.clone();

                join_set.spawn(async move {
                    // println!("freq: {}", frequency);

                    let mut shifted_signal_one = frequency_shift(&*complex_signal_one, frequency, MICROPHONE_SAMPLE_FREQ);

                    shifted_signal_one.append(&mut vec![Complex::new(0.0, 0.0); output_length - shifted_signal_one.len()]);
                    // fft_input_signal_2.append(&mut vec![Complex::new(0.0, 0.0); output_length - signal_two_len]);

                    let mut new_fft_planner: FftPlanner<f64> = FftPlanner::new();
                    let fft = new_fft_planner.plan_fft_forward(output_length);

                    fft.process(&mut shifted_signal_one);
                    let mut frequency_domain_product: Vec<Complex<f64>> = vec![Complex::new(0.0, 0.0); output_length];

                    for i in 0..output_length{
                        let new_value = shifted_signal_one[i] * complex_signal_two[i];
                        frequency_domain_product[i] = new_value;
                    }

                    let ifft = new_fft_planner.plan_fft_inverse(output_length);

                    ifft.process(&mut frequency_domain_product);

                    let output = frequency_domain_product.iter()
                        .map(|complex| complex.abs())
                        .collect::<Vec<f64>>();

                    return (frequency, output);
                });
            }


            for (frequency, output_vec) in join_set.join_all().await {
                for (correlation_index, &element) in output_vec.iter().enumerate() {
                    if element > max {
                        max = element;
                        argmax = correlation_index;

                        if correlation_index >= signal_one_len {
                            argmax = correlation_index - signal_one_len;
                        } else {
                            argmax = correlation_index + signal_one_len - 1;
                        }

                        freq_shift_of_max = frequency;
                    }
                }
            }
            tx.send((argmax, freq_shift_of_max)).expect("Unable to send result of ambiguity function!");
        });

        let result = rx.blocking_recv().expect("Unable to receive result of ambiguity function!");

        result


        // return (argmax, freq_shift_of_max)


        // let root = BitMapBackend::gif("../surface.gif", (1920, 1080), 100).expect("TODO").into_drawing_area();
        //
        // let time_delay = signal_one.len() as f64 / MICROPHONE_SAMPLE_FREQ;
        //
        // let surface_element = |x: usize, y: usize| -> f64 {cross_ambiguity_surface[y][x]};
        //
        // for pitch in 0..157 {
        //     root.fill(&WHITE).expect("TODO");
        //
        //     let mut chart = ChartBuilder::on(&root)
        //         .caption("Cross-ambiguity surface", ("sans-serif", 20))
        //         .build_cartesian_3d(-time_delay..time_delay, self.frequencies[0]..*self.frequencies.last().unwrap(), 0.0..max).expect("TODO");
        //     chart.with_projection(|mut p| {
        //         p.pitch = 1.57 - (1.57 - pitch as f64 / 50.0).abs();
        //         p.scale = 0.7;
        //         p.into_matrix() // build the projection matrix
        //     });
        //
        //     chart
        //         .configure_axes()
        //         .light_grid_style(BLACK.mix(0.15))
        //         .max_light_lines(3)
        //         .draw().expect("TODO");
        //
        //     cross_ambiguity_surface.iter().enumerate();
        //
        //     chart.draw_series(
        //         SurfaceSeries::xoz(
        //             (0..cross_ambiguity_surface.len()).map(|x| x as f64),
        //             (0..cross_ambiguity_surface[0].len()).map(|x| x as f64),
        //             surface_element,
        //         )
        //             .style_func(&|&v| (VulcanoHSL::get_color(v / 5.0)).into()),
        //     ).expect("TODO");
        //
        //     root.present().expect("TODO");
        // }
        //
        // // To avoid the IO failure being ignored silently, we manually call the present function
        // root.present().expect("Unable to write result to file, please make sure 'plotters-doc-data' dir exists under current dir");
        //
        //


    }


}