use std::path::Path;

use iced::{Event, event};
use iced::widget::{button, center, checkbox, text, Column};
use iced::{stream, window};
use iced::{Center, Element, Fill, Subscription, Task};
use iced::futures::channel::mpsc;
use iced::futures::{SinkExt, Stream};
use portaudio::{DeviceIndex, InputStreamCallbackArgs, InputStreamSettings, PortAudio, SampleFormat, StreamParameters};
use tokio::{task};
use iced_futures::futures::StreamExt;


use crate::constants::{self, INTER_SUBSCRIPTION_CHANNEL_SIZE, MIC1_POS, MIC2_POS, MIC3_POS, MIC4_POS, MIC5_POS, MICROPHONE_CHANNEL_COUNT, MICROPHONE_DEVICE_NAME_PREFIX, MICROPHONE_FILTER_FREQ_CENTER, MICROPHONE_FILTER_FREQ_WIDTH, MICROPHONE_FRAMES_PER_CHANNEL_BUFFER, MICROPHONE_MIN_FILTERED_CHANNEL_PEAK, MICROPHONE_SAMPLE_FREQ, MIC_RECORDING_OUTPUT_DIR, MIC_RECORDING_PULSED_OUTPUT_DIR, PA_STREAM_CHANNEL_SIZE, SUBSCRIPTION_STREAM_CHANNEL_SIZE};
use crate::gui::{IcedMessage, Mode};
use crate::localisation::LocalisationMessage;
use crate::microphone::MicrophonesData;
use crate::serial::SerialSenderMessage;
use crate::util::filter::filter_around_freq_in_place;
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

            let filtered_deinterleaved_buffers = deinterleaved_buffers.into_iter().map(|sig| filter_around_freq_in_place(sig, MICROPHONE_SAMPLE_FREQ, MICROPHONE_FILTER_FREQ_CENTER, MICROPHONE_FILTER_FREQ_WIDTH)).collect();

            let microphone_data = MicrophonesData::new(filtered_deinterleaved_buffers, MICROPHONE_CHANNEL_COUNT as usize, MICROPHONE_SAMPLE_FREQ as u32, vec![MIC1_POS, MIC2_POS, MIC3_POS, MIC4_POS, MIC5_POS]);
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


        let mut pulse_recording_count: usize = 0;
    'microphone_worker:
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
                received = pa_stream_rx.recv() =>{
                    if received.is_none() {
                        break;
                    }
        
                    let received = received.unwrap();

                    let mut i = 1;
                    for channel in received.data.iter() {
                        let abs_max = channel.iter().max_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap(); // assume unwrap is fine due to channels being already guaranteed non empty in stream
                        println!("{} {}", i, abs_max);
                        i += 1;
                        if *abs_max < MICROPHONE_MIN_FILTERED_CHANNEL_PEAK {
                            continue 'microphone_worker;
                        }
                    }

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
                        Mode::Localisation | Mode::ChallengeA { target_coords: (_, _) } => {},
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