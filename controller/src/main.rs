mod gui;

use std::sync::Arc;
use std::time::Duration;
use iced::Subscription;
use tokio::task;
use tokio::sync::mpsc;
use gui::{IcedMessage, IcedState};
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let (iced_tx, mut iced_rx) = mpsc::channel(1);

    let iced_tx_ctrlc = iced_tx.clone();
    ctrlc::set_handler(move || {
        iced_tx_ctrlc.blocking_send(IcedMessage::CtrlC).expect("Error sending Ctrl-C handler message");
    }).expect("Error setting Ctrl-C handler");

    let mut state = IcedState::default();
    state.value = 10;

    let iced_tx_test = iced_tx.clone();
    let _test_concurrent_task = task::spawn(async move {
        loop {
            iced_tx_test.send(IcedMessage::TestConcurrent).await.unwrap();
            sleep(Duration::from_secs(1)).await;
        }
    });

    iced::application("KITT controller", IcedState::update, IcedState::view)
    .run_with(move || {
        (state, iced::Task::none())
    })
    .unwrap();
}
