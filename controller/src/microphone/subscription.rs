use std::path::Path;

use iced::widget::canvas::path::lyon_path::geom::euclid::num::Ceil;
use iced::{Event, event};
use iced::widget::{button, center, checkbox, text, Column};
use iced::{stream, window};
use iced::{Center, Element, Fill, Subscription, Task};
use iced::futures::channel::mpsc;
use iced::futures::{SinkExt, Stream};
use portaudio::{DeviceIndex, InputStreamCallbackArgs, InputStreamSettings, PortAudio, SampleFormat, StreamParameters};
use tokio::task;
use iced_futures::futures::StreamExt;


use crate::constants::{self, INTER_SUBSCRIPTION_CHANNEL_SIZE, MIC1_POS, MIC2_POS, MIC3_POS, MIC4_POS, MIC5_POS, MICROPHONE_CHANNEL_BUFFERS_PER_PULSE_COOLDOWN, MICROPHONE_CHANNEL_BUFFERS_PER_PULSE_SEQUENCE, MICROPHONE_CHANNEL_COUNT, MICROPHONE_DEVICE_NAME_PREFIX, MICROPHONE_ENABLE_FILTERING, MICROPHONE_FILTER_FREQ_CENTER, MICROPHONE_FILTER_FREQ_WIDTH, MICROPHONE_FRAMES_PER_CHANNEL_BUFFER, MICROPHONE_RECORDING_PADDING_ZEROS, MICROPHONE_SAMPLE_FREQ, MICROPHONE_SIGNAL_PULSE_ABS_MAX_THRESHOLD, MIC_RECORDING_OUTPUT_DIR, MIC_RECORDING_PULSED_OUTPUT_DIR, PA_STREAM_CHANNEL_SIZE, SUBSCRIPTION_STREAM_CHANNEL_SIZE};
use crate::gui::{IcedMessage, Mode};
use crate::localisation::LocalisationMessage;
use crate::microphone::MicrophonesData;
use crate::serial::SerialSenderMessage;
use crate::signal_processing::filter::filter_around_freq_in_place;
use crate::util::mic::signal_energy;
use crate::util::plot::plot_vector;
use crate::util::wav::channel_to_wav_file;
use iced::futures::channel::mpsc::Sender;

use super::MicrophoneMessage;

fn microphone_worker() -> impl Stream<Item = IcedMessage> {
    stream::channel(SUBSCRIPTION_STREAM_CHANNEL_SIZE, |mut output| async move {
        println!("Microphone worker starting...");
        let (sender, mut receiver) = mpsc::channel::<MicrophoneMessage>(INTER_SUBSCRIPTION_CHANNEL_SIZE);

        if let Err(errmsg) = output.send(IcedMessage::MicrophoneServiceStarted(sender)).await {
            println!("Failed to send message over output channel in microphone worker stream {}", errmsg);
            return;
        }

        let mut localisation_sender: Option<Sender<LocalisationMessage>> = None;
        let mut mode = Mode::default();

        let (pa_stream_tx, mut pa_stream_rx) = tokio::sync::mpsc::channel::<MicrophonesData>(PA_STREAM_CHANNEL_SIZE);
        let pa_handle = PortAudio::new();
        if pa_handle.is_err() {
            println!("Failed to create portaudio handle: {}", pa_handle.unwrap_err());
            println!("Microphone worker exiting...");
            return;
        }
        let pa_handle = pa_handle.unwrap();

        let device_count = pa_handle.device_count();
        if let Err(errmsg) = device_count {
            println!("Failed to obtain microphone device count: {}", errmsg);
            println!("Microphone worker exiting...");
            return;
        }
        let device_count = device_count.unwrap();
        
        let mut device_index = None;
        for i in (0..device_count).map(|i| DeviceIndex(i)) {
            let device_info = pa_handle.device_info(i).unwrap();
            if device_info.name.starts_with(MICROPHONE_DEVICE_NAME_PREFIX) {
                device_index = Some(i);
            }
        }
        if device_index.is_none() {
            println!("Failed to obtain microphone device index");
            println!("Microphone worker exiting...");
            return;
        }
        let device_index = device_index.unwrap();

        let stream_parameters = StreamParameters::<i16>::new(device_index, MICROPHONE_CHANNEL_COUNT, true, 0.0);
        let stream_settings = InputStreamSettings::new(stream_parameters, MICROPHONE_SAMPLE_FREQ, MICROPHONE_FRAMES_PER_CHANNEL_BUFFER);
        let stream_callback = move |InputStreamCallbackArgs { buffer, frames, flags, time }| {
            if (frames as u32) != MICROPHONE_FRAMES_PER_CHANNEL_BUFFER {
                println!("Received unexpected number of frames in audio stream buffer.");
                return portaudio::Continue;
            }

            let mut deinterleaved_buffers: Vec<Vec<f64>>= vec![Vec::with_capacity((MICROPHONE_FRAMES_PER_CHANNEL_BUFFER/(MICROPHONE_CHANNEL_COUNT as u32)) as usize); MICROPHONE_CHANNEL_COUNT as usize];
            for (index, sample) in buffer.iter().enumerate() {
                let value = f64::from(*sample);
                deinterleaved_buffers[index % (MICROPHONE_CHANNEL_COUNT as usize)].push(value as f64);
            }
            
            let microphone_data = MicrophonesData::new(deinterleaved_buffers, MICROPHONE_CHANNEL_COUNT as usize, MICROPHONE_SAMPLE_FREQ as u32, vec![MIC1_POS, MIC2_POS, MIC3_POS, MIC4_POS, MIC5_POS]);
            if let Err(errmsg) = pa_stream_tx.blocking_send(microphone_data) {
                println!("Failed to send message over pa mpsc channel: {}", errmsg);
                return portaudio::Complete;
            }

            portaudio::Continue
        };
        let stream = pa_handle.open_non_blocking_stream(stream_settings, stream_callback);
        if let Err(errmsg) = stream {
            println!("Failed to open portaudio stream: {errmsg}");
            println!("Microphone worker exiting...");
            return;
        }
        let mut stream = stream.unwrap();
        if let Err(errmsg) = stream.start() {
            println!("Failed to start stream: {errmsg}");
            println!("Microphone worker exiting...");
            return;
        }

        let mut buffering_pulse_buffers: Option<Vec<Vec<f64>>> = None;
        let mut buffering_pulse_frame_count: usize = 0;
        let mut pulse_cooldown_count: usize = 0;

        let mut pulse_recording_count: usize = 0;

        loop {
            let stream_state = stream.is_active();
            if let Err(errmsg) = stream_state {
                println!("Failed to obtain pa stream state: {}", errmsg);
                break;
            }
            if !stream_state.unwrap() {
                println!("Pa stream was stopped");
                break;
            }
            tokio::select! {
                received = receiver.next() => {
                    if received.is_none() {
                        break;
                    }
        
                    let received = received.unwrap();
        
                    match received {
                        MicrophoneMessage::ReceivedLocalisationSubscriptionSender(localisation_sender_received) => {
                            localisation_sender = Some(localisation_sender_received);
                        },
                        MicrophoneMessage::ChangedMode(mode_received) => {
                            if let Mode::PulseRecording = mode_received {
                                pulse_recording_count = 0;
                            }
                            mode = mode_received;
                        }
                    }
                }
                received = pa_stream_rx.recv() => {
                    if received.is_none() {
                        break;
                    }
        
                    let mut received = received.unwrap();
                    if pulse_cooldown_count < (MICROPHONE_CHANNEL_BUFFERS_PER_PULSE_COOLDOWN.ceil() as usize) {
                        pulse_cooldown_count += 1;
                        continue;
                    }

                    // TODO: find wayt to slice pulse frames even when interference due to second car. Also find way to remove this interference to improve correlation
                    if buffering_pulse_buffers.is_none() {
                        let mut detected_pulse_start = false;
                        for abs_max in received.data.iter().map(|c| c.iter().max_by(|x, y| x.abs().partial_cmp(&y.abs()).unwrap()).unwrap().abs()) {
                            //println!("{}", abs_max);
                            if abs_max > MICROPHONE_SIGNAL_PULSE_ABS_MAX_THRESHOLD {
                                detected_pulse_start = true;
                                break;
                            }
                        }

                        if !detected_pulse_start {
                            continue;
                        }

                        buffering_pulse_buffers = Some(vec![vec![0.0; (MICROPHONE_RECORDING_PADDING_ZEROS*2) + ((MICROPHONE_CHANNEL_BUFFERS_PER_PULSE_SEQUENCE.ceil() as usize)*(MICROPHONE_FRAMES_PER_CHANNEL_BUFFER as usize))]; MICROPHONE_CHANNEL_COUNT as usize]);
                    }
    
                    let pulse_buffers = buffering_pulse_buffers.as_mut().unwrap();
                    for (i, channel) in received.data.iter().enumerate() {
                        for (j, &x) in channel.iter().enumerate() {
                            pulse_buffers[i][j+MICROPHONE_RECORDING_PADDING_ZEROS+(buffering_pulse_frame_count*(MICROPHONE_FRAMES_PER_CHANNEL_BUFFER as usize))] = x;
                        }
                    }
                    buffering_pulse_frame_count += 1;

                    if buffering_pulse_frame_count < (MICROPHONE_CHANNEL_BUFFERS_PER_PULSE_SEQUENCE.ceil() as usize) {
                        continue;
                    }

                    received.data = if MICROPHONE_ENABLE_FILTERING {
                        buffering_pulse_buffers.take().unwrap().into_iter().map(|sig| filter_around_freq_in_place(sig, MICROPHONE_SAMPLE_FREQ, MICROPHONE_FILTER_FREQ_CENTER, MICROPHONE_FILTER_FREQ_WIDTH)).collect()
                    } else {
                        buffering_pulse_buffers.take().unwrap().into_iter().collect()
                    };
                    buffering_pulse_frame_count = 0;
                    pulse_cooldown_count = 0;
                    
                    match mode {
                        Mode::Inactive | Mode::Manual | Mode::WallTest => {continue},
                        Mode::PulseRecording => {
                            for (i, channel) in received.data.into_iter().enumerate() {
                                channel_to_wav_file(&MIC_RECORDING_PULSED_OUTPUT_DIR.join(Path::new(&format!("recording_{}_mic_{}.wav", pulse_recording_count, i))), &channel, MICROPHONE_SAMPLE_FREQ as u32).unwrap();
                                plot_vector(&channel, &MIC_RECORDING_PULSED_OUTPUT_DIR.join(Path::new(&format!("recording_{}_mic_{}.png", pulse_recording_count, i))), format!("recording {} mic {}", pulse_recording_count, i).as_str(), "time", "amplitude", Some(MICROPHONE_SAMPLE_FREQ)).unwrap();
                            }
                            pulse_recording_count += 1;
                            continue;
                        },
                        Mode::Localisation | Mode::ChallengeA { target_coords: (_, _) } | Mode::ChallengeB { target_coords_a: _, target_coords_b: _ } 
                        | Mode::ChallengeC { target_coords: _ } | Mode::ChallengeD { target_coords: _ } | Mode::FreeChallenge { target_coords: _ } => {},
                    }

                    if localisation_sender.is_none() {
                        continue;
                    }

                    if let Err(errmsg) = localisation_sender.as_mut().unwrap().send(LocalisationMessage::ReceivedMicrophoneData(received)).await {
                        println!("Failed to send message to localisation subscriber from microphone subscriber: {}", errmsg);
                        localisation_sender = None;
                    }
                }
            }
        }

        if let Err(errmsg) = stream.close() {
            println!("Failed to close portaudio stream: {}", errmsg);
            println!("Microphone worker exiting...");
            return;
        }
        println!("Microphone worker exiting...");
    })
}

pub fn microphone_subscriber() -> Subscription<IcedMessage> {
    Subscription::run(microphone_worker)
}