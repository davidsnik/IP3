use iced::{Event, event};
use iced::widget::{button, center, checkbox, text, Column};
use iced::{stream, window};
use iced::{Center, Element, Fill, Subscription, Task};
use tokio::sync::mpsc;
use iced::futures::{SinkExt, Stream};
use tokio::{task};
use iced_futures::futures::StreamExt;

use crate::gui::IcedMessage;

fn ctrlc_worker() -> impl Stream<Item = IcedMessage> {
    stream::channel(8, |mut output| async move {
        let (sender, mut receiver) = mpsc::channel(1);

        ctrlc::set_handler(move || {
            sender.blocking_send(()).expect("Could not send Ctrl-C message")
        }).expect("Error setting Ctrl-C handler");

        receiver.recv().await;
        output.send(IcedMessage::Exit).await.expect("Failed to send Ctrl-C message to IcedState");
    })
}

pub fn ctrlc_subscriber() -> Subscription<IcedMessage> {
    Subscription::run(ctrlc_worker)
}