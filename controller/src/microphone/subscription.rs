use iced::{Event, event};
use iced::widget::{button, center, checkbox, text, Column};
use iced::{stream, window};
use iced::{Center, Element, Fill, Subscription, Task};
use iced::futures::channel::mpsc;
use iced::futures::{SinkExt, Stream};
use tokio::{task};
use iced_futures::futures::StreamExt;

use crate::constants::{self, INTER_SUBSCRIPTION_CHANNEL_SIZE, SUBSCRIPTION_STREAM_CHANNEL_SIZE};
use crate::gui::{IcedMessage, Mode};
use crate::localisation::LocalisationMessage;
use crate::serial::SerialSenderMessage;
use iced::futures::channel::mpsc::Sender;

use super::MicrophoneMessage;

fn microphone_worker() -> impl Stream<Item = IcedMessage> {
    stream::channel(SUBSCRIPTION_STREAM_CHANNEL_SIZE, |mut output| async move {
        let (sender, mut receiver) = mpsc::channel::<MicrophoneMessage>(INTER_SUBSCRIPTION_CHANNEL_SIZE);

        if let Err(errmsg) = output.send(IcedMessage::MicrophoneServiceStarted(sender)).await {
            println!("Failed to send message over output channel in microphone worker stream {}", errmsg);
            return;
        }

        let mut localisation_sender: Option<Sender<LocalisationMessage>> = None;
        let mut mode = Mode::default();

        /*let pa_handle = portaudio::PortAudio::new();
        if pa_handle.is_err() {
            println!("Failed to create portaudio handle: {}", pa_handle.unwrap_err());
            return;
        }
        let pa_handle = pa_handle.unwrap();
        pa_handle.*/

        loop {
            let received = receiver.next().await;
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

        println!("Microphone worker exiting...");
    })
}

pub fn microphone_subscriber() -> Subscription<IcedMessage> {
    Subscription::run(microphone_worker)
}