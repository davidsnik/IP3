use iced::{Event, event};
use iced::widget::{button, center, checkbox, text, Column};
use iced::{stream, window};
use iced::{Center, Element, Fill, Subscription, Task};
use iced::futures::channel::mpsc;
use iced::futures::{SinkExt, Stream};
use tokio::{task};
use iced_futures::futures::StreamExt;

use crate::constants;
use crate::gui::IcedMessage;
use crate::serial::{SerialPortManager, SerialSenderMessage};

fn serial_worker() -> impl Stream<Item = IcedMessage> {
    stream::channel(100, |mut output| async move {
        let (sender, mut receiver) = mpsc::channel::<SerialSenderMessage>(100);

        if let Err(errmsg) = output.send(IcedMessage::SerialServiceStarted(sender)).await {
            println!("Failed to send message over output channel in serial worker stream {}", errmsg);
            return;
        }

        let mut serial_manager = SerialPortManager::new(constants::SERIAL_PORT_PATH.to_string(), constants::SERIAL_BAUDRATE);
        serial_manager.start().await;

        loop {
            tokio::select! {
                recv_msg = serial_manager.recv() => {
                    if recv_msg.is_none() {
                        serial_manager.start().await;
                        continue;
                    }

                    /*if let Err(errmsg) = output.send(IcedMessage::SerialServiceMessage(recv_msg.unwrap())).await {
                        println!("Failed to send message over output channel in serial worker stream {}", errmsg);
                        break;
                    }*/ // TODO

                }

                send_msg = receiver.next() => {
                    if send_msg.is_none() {
                        break;
                    }

                    if let Err(errmsg) = serial_manager.send(send_msg.unwrap()).await {
                        println!("Error occured while attempting to send serial message: {}", errmsg);
                        serial_manager.start().await;
                    }
                }
            }
        }
    })
}

pub fn serial_subscriber() -> Subscription<IcedMessage> {
    Subscription::run(serial_worker)
}