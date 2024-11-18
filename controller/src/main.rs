mod gui;
mod subscriptions;

use gui::IcedState;
use subscriptions::ctrlc_subscriber;

const ARENA_WIDTH: f64 = 5.0; // meters
const ARENA_HEIGHT: f64 = 5.0; // meters

fn main() {
    iced::application("KITT Controller", IcedState::update, IcedState::view)
    .subscription(IcedState::subscription)
    .run_with(move || {
        (IcedState::new(ARENA_WIDTH, ARENA_HEIGHT), iced::Task::none())
    })
    .unwrap();
}
