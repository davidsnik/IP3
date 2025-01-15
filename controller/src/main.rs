mod gui;
mod constants;
mod serial;
mod microphone;
mod localisation;
mod steering;
mod util;
mod signal_processing;

use byteorder::{BigEndian, WriteBytesExt};
use signal_processing::correlate::{self, cross_correlate_signals};
use steering::carmodel::CarModelDataFrame;
use steering::carsteering::{CarSteering, CarSteeringMode};
use util::plot::plot_vector;
use util::wav::wav_file_to_channel;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::time::Duration;


use constants::{ARENA_HEIGHT, MIC_RECORDING_OUTPUT_DIR, MIC_RECORDING_PULSED_OUTPUT_DIR, MIC_RECORDING_PULSELESS_OUTPUT_DIR};
use constants::ARENA_WIDTH;
use constants::MIC1_POS;
use constants::MIC2_POS;
use constants::MIC3_POS;
use constants::MIC4_POS;
use constants::MIC5_POS;
use gui::{IcedState, Mode};
use util::mic::{pa_list_audio_devices, pa_save_recordings};


fn main() {    
    //pa_list_audio_devices();
    //pa_save_recordings(&MIC_RECORDING_PULSELESS_OUTPUT_DIR, 5, Duration::from_secs(10), 44100.0, 5, None);
    
    /*let recording = 0;
    for i in 0..5 {
        for j in 0..5 {
            let (chan_a, _) = wav_file_to_channel(&MIC_RECORDING_PULSED_OUTPUT_DIR.join(Path::new(&format!("recording_{}_mic_{}.wav", recording, i)))).unwrap();
            let (chan_b, _) = wav_file_to_channel(&MIC_RECORDING_PULSED_OUTPUT_DIR.join(Path::new(&format!("recording_{}_mic_{}.wav", recording, j)))).unwrap();
            let correlation = cross_correlate_signals(&chan_a, &chan_b);
            plot_vector(&correlation, &MIC_RECORDING_OUTPUT_DIR.join(Path::new("corellation")).join(Path::new(&format!("corellation_plot_{}_{}.png", i, j))), &format!("corellation plot {} {}", i, j), "n", "magnitude", None).unwrap();
        }
    }*/

    /*let mut steering = CarSteering::new(CarSteeringMode::ChallengeA { target_coords: (2.5, 2.5) });
    let data = CarModelDataFrame {
        position: (2.0, 2.0),
        orientation: PI / 2.0,
        speed: 2.0,
    };
    println!("{:?}", steering.steer(Some(data), Some(vec![])));*/
    
    iced::application("KITT Controller", IcedState::update, IcedState::view)
    .subscription(IcedState::subscription)
    .exit_on_close_request(true)
    .run_with(move || {
        (IcedState::new(ARENA_WIDTH as f32, ARENA_HEIGHT as f32, (MIC1_POS.0 as f32, MIC1_POS.1 as f32, MIC1_POS.2 as f32), 
        (MIC2_POS.0 as f32, MIC2_POS.1 as f32, MIC2_POS.2 as f32), (MIC3_POS.0 as f32, MIC3_POS.1 as f32, MIC3_POS.2 as f32), 
        (MIC4_POS.0 as f32, MIC4_POS.1 as f32, MIC4_POS.2 as f32), (MIC5_POS.0 as f32, MIC5_POS.1 as f32, MIC5_POS.2 as f32)), iced::Task::none())
    })
    .unwrap();
}
