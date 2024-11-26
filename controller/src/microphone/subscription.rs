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

use super::MicrophoneMessage;

fn microphone_worker() -> impl Stream<Item = IcedMessage> {
    stream::channel(100, |mut output| async move {
        let (sender, mut receiver) = mpsc::channel::<MicrophoneMessage>(100);

        if let Err(errmsg) = output.send(IcedMessage::MicrophoneServiceStarted(sender)).await {
            println!("Failed to send message over output channel in serial worker stream {}", errmsg);
            return;
        }

        loop {

        }
    })
}

pub fn microphone_subscriber() -> Subscription<IcedMessage> {
    Subscription::run(microphone_worker)
}