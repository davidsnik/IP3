use crate::subscriptions::ctrlc_subscriber;

use super::arena::Arena;
use super::message::IcedMessage;

use iced::{widget::{button, canvas, column, container, text, Column}, window, Element, Task};
use iced::Subscription;

#[derive(Debug, Default)]
pub struct IcedState {
    pub arena: Arena
}

impl IcedState {
    pub fn new(arena_width: f64, arena_height: f64) -> Self {
        IcedState {arena: Arena {
            arena_width, arena_height, ..Default::default()
        }}
    }

    pub fn subscription(&self) -> Subscription<IcedMessage> {
        let mut subscriptions: Vec<Subscription<IcedMessage>> = vec![];

        subscriptions.push(ctrlc_subscriber());

        Subscription::batch(subscriptions)
    }

    pub fn view(&self) -> Element<'_, IcedMessage> {
        canvas(&self.arena).into()
    }

    pub fn update(&mut self, message: IcedMessage) -> Task<IcedMessage> {
        match message {
            IcedMessage::Exit => window::get_latest().and_then(window::close),
        }
    }
}