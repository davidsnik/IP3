mod gui;
mod constants;
mod serial;
mod microphone;
mod localisation;
mod steering;
mod util;
mod signals_processing;

use std::path::{Path, PathBuf};
use std::time::Duration;

use constants::ARENA_HEIGHT;
use constants::ARENA_WIDTH;
use constants::MIC1_POS;
use constants::MIC2_POS;
use constants::MIC3_POS;
use constants::MIC4_POS;
use constants::MIC5_POS;
use gui::IcedState;
use crate::localisation::localiser::{DeconvolutionLocaliser, Localiser};

#[tokio::main]
async fn main() {
    // lists devices used for determining correct device index for microphones
    /*
    let pa_handle = portaudio::PortAudio::new().unwrap();
    for i in 0..pa_handle.device_count().unwrap() {
        let device_info = pa_handle.device_info(portaudio::DeviceIndex(i)).unwrap();
        println!("index: {}, name: {}", i, device_info.name);
    }
    */

    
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
