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
use crate::serial::SerialSenderMessage;

use super::SteeringMessage;

fn steering_worker() -> impl Stream<Item = IcedMessage> {
    stream::channel(SUBSCRIPTION_STREAM_CHANNEL_SIZE, |mut output| async move {
        println!("Steering worker starting...");
        let (sender, mut receiver) = mpsc::channel::<SteeringMessage>(INTER_SUBSCRIPTION_CHANNEL_SIZE);

        if let Err(errmsg) = output.send(IcedMessage::SteeringServiceStarted(sender)).await {
            println!("Failed to send message over output channel in steering worker stream {}", errmsg);
            println!("Steering worker exiting...");
            return;
        }

        let mut serial_sender: Option<Sender<SerialSenderMessage>> = None;
        let mut mode = Mode::default();
        let mut left_sensor = Vec::new();
        let mut right_sensor = Vec::new();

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
                SteeringMessage::ChangedMode(mode_received) => {
                    mode = mode_received;
                }
                SteeringMessage::ReceivedNewLocation(location) => {
                    // TODO
                    println!("Estimate x: {}\n Estimate y: {}\n Error: {}", location.position.0, location.position.1, location.error)
                }
                /*SteeringMessage::UltrasoneData(left, right) => {
                    left_sensor.insert(left);
                    if left_sensor > BUFFER_SIZE {
                        left_sensor.pop();
                    }

                    right_sensor.insert(right);
                    if right_sensor > BUFFER_SIZE {
                        right_sensor.pop();
                    }
                    
                    left_sensor.sort();
                    right_sensor.sort();

                    let mut left_median = 0.0;
                    let mut right_median = 0.0;

                    if BUFFER_SIZE % 2 == 0 {
                        left_median = Some((left_sensor[BUFFER_SIZE / 2 - 1] as f64 + left_sensor[BUFFER_SIZE / 2 - 1] as f64) / 2.0);
                        right_median = Some((right_sensor[BUFFER_SIZE / 2 - 1] as f64 + right_sensor[BUFFER_SIZE / 2 - 1] as f64) / 2.0);
                    } else {
                        left_median = Some(left_sensor[BUFFER_SIZE / 2] as f64);
                        right_median = Some(right_sensor[BUFFER_SIZE / 2] as f64);
                    }

                    let mut sensor_data = Vec::new(left_median, right_median);*/
                SteeringMessage::UltrasoneDataLeft(dist) => {   
                    left_sensor.insert(0, dist);
                    if left_sensor > BUFFER_SIZE {
                        left_sensor.pop();
                    }

                    left_sensor.sort();
                    let mut left_median = 0.0;

                    if BUFFER_SIZE % 2 == 0 {
                        left_median = Some((left_sensor[BUFFER_SIZE / 2 - 1] as f64 + left_sensor[BUFFER_SIZE / 2 - 1] as f64) / 2.0);
                    }
                    else {
                        left_median = Some(left_sensor[BUFFER_SIZE / 2] as f64);
                    }


                },
                SteeringMessage::UltrasoneDataRight(dist) => {
                    right_sensor.insert(0, dist);
                    if right_sensor > BUFFER_SIZE {
                        right_sensor.pop();
                    }

                    right_sensor.sort();
                    let mut left_median = 0.0;

                    if BUFFER_SIZE % 2 == 0 {
                        left_median = Some((right_sensor[BUFFER_SIZE / 2 - 1] as f64 + right_sensor[BUFFER_SIZE / 2 - 1] as f64) / 2.0);
                    }
                    else {
                        left_median = Some(right_sensor[BUFFER_SIZE / 2] as f64);
                    }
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