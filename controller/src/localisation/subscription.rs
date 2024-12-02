use std::error::Error;
use std::path::PathBuf;
use iced::{Event, event};
use iced::widget::{button, center, checkbox, text, Column};
use iced::{stream, window};
use iced::{Center, Element, Fill, Subscription, Task};
use iced::futures::channel::mpsc;
use iced::futures::{SinkExt, Stream};
use tokio::{task};
use iced_futures::futures::StreamExt;
use iced::futures::channel::mpsc::Sender;

use crate::constants::{self, INTER_SUBSCRIPTION_CHANNEL_SIZE, SUBSCRIPTION_STREAM_CHANNEL_SIZE};
use crate::gui::{IcedMessage, Mode};
use crate::localisation::localiser::{DeconvolutionLocaliser, Localiser};
use crate::localisation::location::Location;
use crate::steering::SteeringMessage;
use crate::util::wav::samples_from_wav_file;
use super::LocalisationMessage;

fn localisation_worker() -> impl Stream<Item = IcedMessage> {
    stream::channel(SUBSCRIPTION_STREAM_CHANNEL_SIZE, |mut output| async move {
        println!("Localisation worker starting...");
        let (sender, mut receiver) = mpsc::channel::<LocalisationMessage>(INTER_SUBSCRIPTION_CHANNEL_SIZE);

        if let Err(errmsg) = output.send(IcedMessage::LocalisationServiceStarted(sender)).await {
            println!("Failed to send message over output channel in localisation worker stream {}", errmsg);
            println!("Localisation worker exiting...");
            return;
        }

        let mut steering_sender: Option<Sender<SteeringMessage>> = None;
        let mut mode = Mode::default();

        loop {
            let received = receiver.next().await;
            if received.is_none() {
                break;
            }
            
            match mode {
                Mode::Inactive | Mode::Manual | Mode::WallTest => {continue;},
                Mode::Localisation | Mode::ChallengeA { target_coords: (_, _) } => {},
            }

            let received = received.unwrap();

            // TODO: Include this and do not unwrap
            let ref_mic_data_path = PathBuf::from("assets/recordings/reference_trimmed.wav");
            let ref_mic_data = samples_from_wav_file(&ref_mic_data_path).expect("Something went wrong whilst reading the reference microphone data!");
            let deconvolution_localiser = DeconvolutionLocaliser::new(ref_mic_data, None);
            
            match received {
                LocalisationMessage::ReceivedSteeringSubscriptionSender(steering_sender_received) => {
                    steering_sender = Some(steering_sender_received);
                },
                LocalisationMessage::ChangedMode(mode_received) => {
                    mode = mode_received;
                },
                LocalisationMessage::ReceivedMicrophoneData(microphone_data) => {
                    let location = deconvolution_localiser.solve(&microphone_data);
                    if let Some(steering_sender_unwrapped) = steering_sender.as_mut() {
                        if let Err(err) = steering_sender_unwrapped.send(SteeringMessage::ReceivedNewLocation(location.clone())).await {
                            eprintln!("An error occurred whilst trying to send the new location to the steering module: {err}");
                            steering_sender = None;
                        }
                    }
                    if let Err(err) = output.send(IcedMessage::UpdatedLocaliserLocation(location)).await {
                        eprintln!("An error occured whilst trying to send the new location to iced update function: {err}");
                        break;
                    }
                }
            }
        }
        println!("Localisation worker exiting...");
    })
}

pub fn localisation_subscriber() -> Subscription<IcedMessage> {
    Subscription::run(localisation_worker)
}