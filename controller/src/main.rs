mod gui;

use std::sync::Arc;
use tokio::task;
use tokio::sync::mpsc;
use gui::State;

#[tokio::main]
async fn main() {
    let (ctrlc_tx, mut ctrlc_rx) = mpsc::channel(1);
    ctrlc::set_handler(move || {
        ctrlc_tx.blocking_send(()).expect("Error sending Ctrl-C handler message");
    }).expect("Error setting Ctrl-C handler");

    let mut state = State::default();
    state.value = 10;

    iced::application("KITT controller", State::update, State::view)
    .run_with(move || {
        (state, iced::Task::none())
    }).unwrap();
}
