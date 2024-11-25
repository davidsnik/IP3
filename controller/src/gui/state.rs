use crate::serial::SerialPortSenderMessage;
use crate::subscriptions::serial::serial_subscriber;

use super::arena::Arena;
use super::message::IcedMessage;

use iced::futures::SinkExt;
use iced::Event as IcedEvent;
use iced::{widget::canvas, window, Element, Task};
use iced::Subscription;
use iced::futures::channel::mpsc::Sender;
use iced::keyboard::Event as KeyboardEvent;
use iced::keyboard::Key as KeyboardKey;
use iced_futures::futures::StreamExt;



#[derive(Debug, Default)]
pub struct IcedState {
    pub arena: Arena,
    pub serial_sender: Option<Sender<SerialPortSenderMessage>>
}

impl IcedState {
    pub fn new(arena_width: f64, arena_height: f64) -> Self {
        IcedState { arena: Arena {
            arena_width, arena_height, ..Default::default()
        }, ..Default::default()}
    }

    pub fn subscription(&self) -> Subscription<IcedMessage> {
        let mut subscriptions: Vec<Subscription<IcedMessage>> = vec![];

        subscriptions.push(iced::event::listen().map(IcedMessage::IcedEventOccured));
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
                Task::none()
            },
            IcedMessage::IcedEventOccured(iced_event) => {
                // TODO
                match iced_event {
                    IcedEvent::Keyboard(keyboard_event) => {
                        if self.serial_sender.is_none() {
                            return Task::none();
                        }
                        let mut serial_sender = self.serial_sender.as_ref().unwrap().clone();
                        match keyboard_event {
                            KeyboardEvent::KeyPressed { key, modified_key, physical_key, location, modifiers, text } => {
                                match key {
                                    KeyboardKey::Character(c) => {
                                        //println!("{}", c.as_str());
                                        match c.as_str() {
                                            "w" => {tokio::task::spawn(async move {serial_sender.send(SerialPortSenderMessage::ChangeMotorPWM(165)).await.unwrap();});},
                                            "a" => {tokio::task::spawn(async move {serial_sender.send(SerialPortSenderMessage::ChangeDirectionPwm(100)).await.unwrap();});},
                                            "s" => {tokio::task::spawn(async move {serial_sender.send(SerialPortSenderMessage::ChangeMotorPWM(135)).await.unwrap();});},
                                            "d" => {tokio::task::spawn(async move {serial_sender.send(SerialPortSenderMessage::ChangeDirectionPwm(200)).await.unwrap();});},
                                            _ => {},
                                        }
                                    },
                                    _ => {},
                                }
                            },
                            KeyboardEvent::KeyReleased { key, location, modifiers } => {
                                match key {
                                    KeyboardKey::Character(c) => {
                                        //println!("{}", c.as_str());
                                        match c.as_str() {
                                            "w" => {tokio::task::spawn(async move {serial_sender.send(SerialPortSenderMessage::ChangeMotorPWM(150)).await.unwrap();});},
                                            "a" => {tokio::task::spawn(async move {serial_sender.send(SerialPortSenderMessage::ChangeDirectionPwm(150)).await.unwrap();});},
                                            "s" => {tokio::task::spawn(async move {serial_sender.send(SerialPortSenderMessage::ChangeMotorPWM(150)).await.unwrap();});},
                                            "d" => {tokio::task::spawn(async move {serial_sender.send(SerialPortSenderMessage::ChangeDirectionPwm(150)).await.unwrap();});},
                                            _ => {},
                                        }
                                    },
                                    _ => {},
                                }
                            },
                            _ => {}
                        }
                    },
                    _ => {},
                }
                Task::none()
            },
            IcedMessage::Exit => window::get_latest().and_then(window::close),
        }
    }
}