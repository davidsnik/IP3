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

use crate::constants::{self, INTER_SUBSCRIPTION_CHANNEL_SIZE, LOCALISER_MAXIMUM_ERROR, MICROPHONE_SAMPLE_FREQ, SUBSCRIPTION_STREAM_CHANNEL_SIZE};
use crate::gui::{IcedMessage, Mode};
use crate::localisation::localisation_mode::LocalisationMode;
use crate::localisation::localiser::{AmbiguityDynamicRefLocaliser, CorrelationDynamicRefLocaliser, CorrelationPairwiseLocaliser, CorrelationStaticRefLocaliser, Localiser};
use crate::localisation::location::Location;
use crate::microphone::MicrophonesData;
use crate::steering::SteeringMessage;
use crate::util::wav::{samples_from_wav_file, wav_file_to_channel};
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
        let mut localisation_mode: Option<LocalisationMode> = None;

        loop {
            let received = receiver.next().await;
            if received.is_none() {
                break;
            }

            let received = received.unwrap();

            match mode {
                Mode::Inactive | Mode::Manual | Mode::WallTest | Mode::PulseRecording => {continue;},
                Mode::Localisation |
                Mode::ChallengeA { target_coords: _ } |
                Mode::ChallengeB { target_coords_a: _, target_coords_b: _ } |
                Mode::ChallengeC { target_coords: _ } |
                Mode::ChallengeD { target_coords: _ } |
                Mode::FreeChallenge { target_coords: _ } => {},

            }
            
            // let ref_mic_data_path = PathBuf::from("assets/recordings/reference_diamond_1cm.wav");
            // let ref_mic_data = MicrophonesData::new(vec![wav_file_to_channel(&ref_mic_data_path).expect("Something went wrong whilst reading the reference microphone data!").0], 1, MICROPHONE_SAMPLE_FREQ as u32, vec![]);
            let mut static_ref_localiser = CorrelationStaticRefLocaliser::new(None);
            let mut pairwise_localiser = CorrelationPairwiseLocaliser::new(None);
            let mut dynamic_ref_localiser = CorrelationDynamicRefLocaliser::new(None);
            let mut ambiguity_dyn_ref_localiser = AmbiguityDynamicRefLocaliser::new(None);
            
            match received {
                LocalisationMessage::ReceivedSteeringSubscriptionSender(steering_sender_received) => {
                    steering_sender = Some(steering_sender_received);
                },
                LocalisationMessage::ChangedMode(mode_received) => {
                    mode = mode_received;
                },
                LocalisationMessage::ChangedLocalisationMode(new_localisation_mode) => {
                    println!("received: {}", &new_localisation_mode);
                    localisation_mode = Some(new_localisation_mode);
                }
                LocalisationMessage::ReceivedMicrophoneData(microphone_data) => {
                    
                    let location = match &localisation_mode {
                        Some(mode) => {
                            match mode {
                                LocalisationMode::StaticRefCorrelation => {static_ref_localiser.solve(&microphone_data)},
                                LocalisationMode::PairwiseCorrelation => {pairwise_localiser.solve(&microphone_data)},
                                LocalisationMode::DynamicRefCorrelation => {dynamic_ref_localiser.solve(&microphone_data)},
                                LocalisationMode::AmbiguityDynamicRef => {ambiguity_dyn_ref_localiser.solve(&microphone_data)}
                            }
                        },
                        None => {continue;}
                    };
                    
                    if location.error > LOCALISER_MAXIMUM_ERROR {
                        continue;
                    }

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