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
use crate::serial::SerialSenderMessage;

use super::SteeringMessage;

fn steering_worker() -> impl Stream<Item = IcedMessage> {
    stream::channel(100, |mut output| async move {
        let (sender, mut receiver) = mpsc::channel::<SteeringMessage>(100);

        if let Err(errmsg) = output.send(IcedMessage::SteeringServiceStarted(sender)).await {
            println!("Failed to send message over output channel in steering worker stream {}", errmsg);
            return;
        }

        let mut serial_sender: Option<Sender<SerialSenderMessage>> = None;

        loop {
            let received = receiver.next().await;
            if received.is_none() {
                break;
            }

            let received = received.unwrap();

            match received {
                SteeringMessage::ReceivedSerialSubscriptionSender(serial_sender_received) => {
                    serial_sender = Some(serial_sender_received);
                },
                SteeringMessage::ReceivedNewLocation(location) => {
                    // TODO
                    println!("Estimate x: {}\n Estimate y: {}\n Error: {}", location.position.0, location.position.1, location.error)
                }
                SteeringMessage::UltrasoneData(left, right) => {
                    // TODO
                },
                SteeringMessage::VoltageData(voltage) => {
                    // TODO
                },
            }
        }

        println!("Steering worker exiting...");
        
    })
}

pub fn steering_subscriber() -> Subscription<IcedMessage> {
    Subscription::run(steering_worker)
}