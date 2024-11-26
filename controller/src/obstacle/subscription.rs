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

use super::ObstacleMessage;

fn obstacle_worker() -> impl Stream<Item = IcedMessage> {
    stream::channel(100, |mut output| async move {
        let (sender, mut receiver) = mpsc::channel::<ObstacleMessage>(100);

        if let Err(errmsg) = output.send(IcedMessage::ObstacleServiceStarted(sender)).await {
            println!("Failed to send message over output channel in obstacle worker stream {}", errmsg);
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
                ObstacleMessage::ReceivedSteeringSubscriptionSender(steering_sender_received) => {
                    steering_sender = Some(steering_sender_received);
                },
                ObstacleMessage::UltrasoneData(_, _) => {
                    // TODO
                },
                ObstacleMessage::VoltageData(_) => {
                    // TODO
                },
            }
        }

        println!("Obstacle worker exiting...");
    })
}

pub fn obstacle_subscriber() -> Subscription<IcedMessage> {
    Subscription::run(obstacle_worker)
}