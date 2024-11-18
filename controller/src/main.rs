mod gui;
mod subscriptions;
mod serial;
mod constants;

use gui::IcedState;

fn main() {
    iced::application("KITT Controller", IcedState::update, IcedState::view)
    .subscription(IcedState::subscription)
    .exit_on_close_request(true)
    .run_with(move || {
        (IcedState::new(constants::ARENA_WIDTH, constants::ARENA_HEIGHT), iced::Task::none())
    })
    .unwrap();
}
