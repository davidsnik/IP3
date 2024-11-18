mod gui;
mod subscriptions;
mod serial;

use gui::IcedState;

const ARENA_WIDTH: f64 = 5.0; // meters
const ARENA_HEIGHT: f64 = 5.0; // meters

fn main() {
    iced::application("KITT Controller", IcedState::update, IcedState::view)
    .subscription(IcedState::subscription)
    .exit_on_close_request(true)
    .run_with(move || {
        (IcedState::new(ARENA_WIDTH, ARENA_HEIGHT), iced::Task::none())
    })
    .unwrap();
}
