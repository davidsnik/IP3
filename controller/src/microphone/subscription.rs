use iced::{Event, event};
use iced::widget::{button, center, checkbox, text, Column};
use iced::{stream, window};
use iced::{Center, Element, Fill, Subscription, Task};
use iced::futures::channel::mpsc;
use iced::futures::{SinkExt, Stream};
use portaudio::{DeviceIndex, InputStreamCallbackArgs, InputStreamSettings, PortAudio, SampleFormat, StreamParameters};
use tokio::{task};
use iced_futures::futures::StreamExt;


use crate::constants::{self, INTER_SUBSCRIPTION_CHANNEL_SIZE, MIC1_POS, MIC2_POS, MIC3_POS, MIC4_POS, MIC5_POS, MICROPHONE_CHANNEL_COUNT, MICROPHONE_DEVICE_INDEX, MICROPHONE_FRAMES_PER_BUFFER, MICROPHONE_SAMPLE_FREQ, PA_STREAM_CHANNEL_SIZE, SUBSCRIPTION_STREAM_CHANNEL_SIZE};
use crate::gui::{IcedMessage, Mode};
use crate::localisation::LocalisationMessage;
use crate::microphone::MicrophonesData;
use crate::serial::SerialSenderMessage;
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
        let stream_parameters = StreamParameters::<i16>::new(DeviceIndex(MICROPHONE_DEVICE_INDEX), MICROPHONE_CHANNEL_COUNT, true, 0.0);
        let stream_settings = InputStreamSettings::new(stream_parameters, MICROPHONE_SAMPLE_FREQ, MICROPHONE_FRAMES_PER_BUFFER);
        let stream_callback = move |InputStreamCallbackArgs { buffer, frames, flags, time }| {
            if (frames as u32) != MICROPHONE_FRAMES_PER_BUFFER {
                println!("Received unexpected number of frames in audio stream buffer.");
                return portaudio::Continue;
            }

            let mut deinterleaved_buffers = vec![vec![0.0 as f64; (MICROPHONE_FRAMES_PER_BUFFER/(MICROPHONE_CHANNEL_COUNT as u32)) as usize]; MICROPHONE_CHANNEL_COUNT as usize];
            for (i, frame) in buffer.iter().enumerate() {
                let mic = i % (MICROPHONE_CHANNEL_COUNT as usize);
                let deinterleaved_i = i / (MICROPHONE_CHANNEL_COUNT as usize);
                deinterleaved_buffers[mic][deinterleaved_i] = f64::from(*frame);
            }

            // TODO filter the deinterleived buffers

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
                            mode = mode_received;
                        }
                    }
                }
                received = pa_stream_rx.recv() =>{
                    if received.is_none() {
                        break;
                    }
        
                    let received = received.unwrap();

                    match mode {
                        Mode::Inactive | Mode::Manual => {continue},
                        _ => {},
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