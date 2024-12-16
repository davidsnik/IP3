use std::{path::Path, time::Duration};
use portaudio::{DeviceIndex, Flow, InputStreamCallbackArgs, InputStreamSettings, PortAudio, Sample, StreamParameters};

use crate::microphone::{self, MicrophonesData};

use super::{filter::filter_around_freq_in_place, plot::plot_vector, wav::channel_to_wav_file};


pub fn pa_list_audio_devices() {
    let pa_handle = PortAudio::new().unwrap();
    for i in 0..pa_handle.device_count().unwrap() {
        let device_info = pa_handle.device_info(DeviceIndex(i)).unwrap();
        println!("index: {}, name: {}", i, device_info.name);
    }
}

// Assumes audio to be interleaved
pub fn pa_save_recordings(output_dir_path: &Path, pa_device_index: u32, recording_duration: Duration, sample_freq: f64, channel_count: i32, filter_params: Option<(f64, f64)>) {
    if !output_dir_path.is_dir() {
        panic!("Given output dir does not exist!");
    }

    let (pa_stream_tx, mut pa_stream_rx) = tokio::sync::mpsc::channel::<Vec<Vec<f64>>>(1);
    let pa_handle = PortAudio::new();
    if pa_handle.is_err() {
        panic!("Failed to create portaudio handle: {}", pa_handle.unwrap_err());
    }
    let pa_handle = pa_handle.unwrap();

    let device_index = DeviceIndex(pa_device_index);
    let frames_per_channel_buff = (recording_duration.as_secs_f64() * sample_freq) as u32;

    let stream_parameters = StreamParameters::<i16>::new(device_index, channel_count, true, 0.0);
    let stream_settings = InputStreamSettings::new(stream_parameters, sample_freq, frames_per_channel_buff);
    let stream_callback = move |InputStreamCallbackArgs { buffer, frames, flags: _, time: _ }| {
        if (frames as u32) != frames_per_channel_buff {
            panic!("Received unexpected number of frames in audio stream buffer.");
        }

        let mut deinterleaved_buffers: Vec<Vec<f64>>= vec![Vec::with_capacity((frames_per_channel_buff/(channel_count as u32)) as usize); channel_count as usize];
        for (index, sample) in buffer.iter().enumerate() {
            let value = f64::from(*sample);
            deinterleaved_buffers[index % (channel_count as usize)].push(value as f64);
        }

        if let Err(errmsg) = pa_stream_tx.blocking_send(deinterleaved_buffers) {
            panic!("Failed to send message over pa mpsc channel: {}", errmsg);
        }

        portaudio::Complete
    };
    let stream = pa_handle.open_non_blocking_stream(stream_settings, stream_callback);
    if let Err(errmsg) = stream {
        panic!("Failed to open portaudio stream: {errmsg}");
    }
    let mut stream = stream.unwrap();
    if let Err(errmsg) = stream.start() {
        panic!("Failed to start stream: {errmsg}");
    }

    let save = |buffers: &Vec<Vec<f64>>, postfix: &str| {
        for (i, buffer) in buffers.iter().enumerate() {
            let plot_output_path = output_dir_path.join(format!("recording_{}_{}.png", i+1, postfix));
            let wav_output_path = output_dir_path.join(format!("recording_{}_{}.wav", i+1, postfix));
            channel_to_wav_file(&wav_output_path, buffer, sample_freq as u32).unwrap();
            plot_vector(buffer, &plot_output_path, format!("recording {} {}", i+1, postfix).as_str(), "time", "amplitude", Some(sample_freq)).unwrap();
        }
    };

    let deinterleaved_buffers = pa_stream_rx.blocking_recv().unwrap();
    save(&deinterleaved_buffers, "unfiltered");
    
    if let Some((filter_freq_center, filter_freq_width)) = filter_params {
        let filtered_deinterleaved_buffers = deinterleaved_buffers.into_iter().map(|sig| filter_around_freq_in_place(sig, sample_freq, filter_freq_center, filter_freq_width)).collect();
        save(&filtered_deinterleaved_buffers, "filtered");
    }


}

pub fn signal_energy(sig: &Vec<f64>) -> f64 {
    let mut power = 0.0;
    for x in sig {
        power += x.powi(2);
    }
    return power;
}