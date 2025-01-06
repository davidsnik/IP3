use num_complex::{Complex, Complex64};
use rustfft::FftPlanner;
use crate::constants::MICROPHONE_SAMPLE_FREQ;
use crate::signal_processing::correlate::cross_correlate_signals_complex_signal_two_precomp;
use crate::signal_processing::frequency_shift::frequency_shift;

pub struct Ambiguity {
    frequencies: Vec<f64>,
}

impl Ambiguity {
    pub fn new(minimum_frequency: f64, maximum_frequency: f64, frequency_density: usize) -> Self {

        assert!(frequency_density > 1);

        let frequency_step = (maximum_frequency - minimum_frequency) / (frequency_density - 1) as f64;
        let mut frequencies = vec![];
        
        let mut frequency = minimum_frequency;

        for _ in 0..frequency_density {
            frequencies.push(frequency);
            frequency += frequency_step;
        }
        println!("freq: {:?}", frequencies);
        Self {
            frequencies
        }
    }

    pub fn find_peak(&self, signal_one: &[f64], signal_two: &[f64]) -> (usize, f64) { // index and frequency shift

        // let mut cross_ambiguity_surface: Vec<Vec<f64>> = vec![Vec::with_capacity(signal_one.len()); self.frequencies.len()];

        let mut fft_planner: FftPlanner<f64> = FftPlanner::new();

        let complex_signal_one = signal_one.iter()
            .map(|&float| Complex64::new(float, 0.0))
            .collect::<Vec<Complex64>>();

        let mut complex_signal_two = signal_two.iter()
            .map(|&float| Complex64::new(float, 0.0))
            .collect::<Vec<Complex64>>();
        
        // do this outside of the loop, to avoid unnecessary computations
        complex_signal_two.append(&mut vec![Complex::new(0.0, 0.0); complex_signal_two.len() - 1]);
        let fft = fft_planner.plan_fft_forward(complex_signal_two.len());
        fft.process(&mut complex_signal_two);
        complex_signal_two = complex_signal_two.iter().map(|val| val.conj()).collect();
        
        let mut max = 0.0;
        let mut freq_shift_of_max = 0.0;
        let mut argmax: usize = 0;

        for &frequency in self.frequencies.iter() {

            let shifted_signal_one = frequency_shift(&complex_signal_one, frequency, MICROPHONE_SAMPLE_FREQ);

            let cross_correlation = cross_correlate_signals_complex_signal_two_precomp(&shifted_signal_one, &complex_signal_two, &mut fft_planner);

            for (correlation_index, &element) in cross_correlation.iter().enumerate() {
                if element > max {
                    max = element;
                    argmax = correlation_index;
                    freq_shift_of_max = frequency;
                }
            }
            
        }

        (argmax, freq_shift_of_max)
        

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