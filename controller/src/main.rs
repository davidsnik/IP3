mod gui;
mod constants;
mod serial;
mod obstacle;
mod microphone;
mod localisation;
mod steering;



use std::time::Duration;

use gui::IcedState;
use serial::SerialPortManager;
use serial::SerialReceiverMessage;
use serial::SerialSenderMessage;
use serial::SerialStatusRequest;
use serialport::SerialPortType;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    iced::application("KITT Controller", IcedState::update, IcedState::view)
    .subscription(IcedState::subscription)
    .exit_on_close_request(true)
    .run_with(move || {
        (IcedState::new(constants::ARENA_WIDTH, constants::ARENA_HEIGHT), iced::Task::none())
    })
    .unwrap();
}
