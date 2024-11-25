use crate::serial::SerialPortSenderMessage;
use crate::subscriptions::serial::serial_subscriber;
use crate::ultrasone_buffer::UltraSoneBuffer;

use super::arena::Arena;
use super::message::IcedMessage;

use iced::{widget::canvas, window, Element, Task};
use iced::Subscription;
use iced::futures::channel::mpsc::Sender;

#[derive(Debug, Default)]
pub struct IcedState {
    pub arena: Arena,
    pub serial_sender: Option<Sender<SerialPortSenderMessage>>,
    pub ultrasone_buffer: UltraSoneBuffer,
}

impl IcedState {
    pub fn new(arena_width: f64, arena_height: f64) -> Self {
        IcedState {
            arena: Arena {
                arena_width, arena_height, ..Default::default()
            },
            ultrasone_buffer: UltraSoneBuffer::new(),
            ..Default::default()}
    }

    pub fn subscription(&self) -> Subscription<IcedMessage> {
        let mut subscriptions: Vec<Subscription<IcedMessage>> = vec![];

        subscriptions.push(serial_subscriber());

        Subscription::batch(subscriptions)
    }

    pub fn view(&self) -> Element<'_, IcedMessage> {
        canvas(&self.arena).into()
    }

    pub fn update(&mut self, message: IcedMessage) -> Task<IcedMessage> {
        match message {
            IcedMessage::SerialServiceStarted(serial_sender) => {
                self.serial_sender = Some(serial_sender);
                Task::none()
            },
            IcedMessage::SerialServiceMessage(serial_port_receiver_message) => {
                // TODO

                self.ultrasone_buffer.handle_new_message(serial_port_receiver_message);

                Task::none()
            },
            IcedMessage::Exit => window::get_latest().and_then(window::close),
        }
    }
}