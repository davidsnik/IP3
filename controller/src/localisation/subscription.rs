use iced::{Event, event};
use iced::widget::{button, center, checkbox, text, Column};
use iced::{stream, window};
use iced::{Center, Element, Fill, Subscription, Task};
use iced::futures::channel::mpsc;
use iced::futures::{SinkExt, Stream};
use tokio::{task};
use iced_futures::futures::StreamExt;
use iced::futures::channel::mpsc::Sender;

use crate::constants;
use crate::gui::IcedMessage;
use crate::steering::SteeringMessage;

use super::LocalisationMessage;

fn localisation_worker() -> impl Stream<Item = IcedMessage> {
    stream::channel(100, |mut output| async move {
        let (sender, mut receiver) = mpsc::channel::<LocalisationMessage>(100);

        if let Err(errmsg) = output.send(IcedMessage::LocalisationServiceStarted(sender)).await {
            println!("Failed to send message over output channel in localisation worker stream {}", errmsg);
            return;
        }

        let mut steering_sender: Option<Sender<SteeringMessage>> = None;

        loop {
            let received = receiver.next().await;
            if received.is_none() {
                break;
            }

            let received = received.unwrap();

            match received {
                LocalisationMessage::ReceivedSteeringSubscriptionSender(steering_sender_received) => {
                    steering_sender = Some(steering_sender_received);
                },
            }
        }

        println!("Localisation worker exiting...");
    })
}

pub fn localisation_subscriber() -> Subscription<IcedMessage> {
    Subscription::run(localisation_worker)
}