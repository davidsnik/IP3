use crate::localisation::localisation_subscriber;
use crate::localisation::LocalisationMessage;
use crate::microphone::microphone_subscriber;
use crate::microphone::MicrophoneMessage;
use crate::obstacle::obstacle_subscriber;
use crate::obstacle::ObstacleMessage;
use crate::serial::SerialSenderMessage;
use crate::serial::serial_subscriber;
use crate::steering::steering_subscriber;
use crate::steering::SteeringMessage;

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

    pub serial_sender: Option<Sender<SerialSenderMessage>>,
    pub obstacle_sender: Option<Sender<ObstacleMessage>>,
    pub microphone_sender: Option<Sender<MicrophoneMessage>>,
    pub localisation_sender: Option<Sender<LocalisationMessage>>,
    pub steering_sender: Option<Sender<SteeringMessage>>,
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
        subscriptions.push(obstacle_subscriber());
        subscriptions.push(microphone_subscriber());
        subscriptions.push(localisation_subscriber());
        subscriptions.push(steering_subscriber());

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
            IcedMessage::ObstacleServiceStarted(obstacle_sender) => {
                self.obstacle_sender = Some(obstacle_sender);
                Task::none()
            },
            IcedMessage::MicrophoneServiceStarted(microphone_sender) => {
                self.microphone_sender = Some(microphone_sender);
                Task::none()
            },
            IcedMessage::LocalisationServiceStarted(localisation_sender) => {
                self.localisation_sender = Some(localisation_sender);
                Task::none()
            },
            IcedMessage::SteeringServiceStarted(steering_sender) => {
                self.steering_sender = Some(steering_sender);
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
                                            "w" => {tokio::task::spawn(async move {serial_sender.send(SerialSenderMessage::ChangeMotorPWM(165)).await.unwrap();});},
                                            "a" => {tokio::task::spawn(async move {serial_sender.send(SerialSenderMessage::ChangeDirectionPWM(100)).await.unwrap();});},
                                            "s" => {tokio::task::spawn(async move {serial_sender.send(SerialSenderMessage::ChangeMotorPWM(135)).await.unwrap();});},
                                            "d" => {tokio::task::spawn(async move {serial_sender.send(SerialSenderMessage::ChangeDirectionPWM(200)).await.unwrap();});},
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
                                            "w" => {tokio::task::spawn(async move {serial_sender.send(SerialSenderMessage::ChangeMotorPWM(150)).await.unwrap();});},
                                            "a" => {tokio::task::spawn(async move {serial_sender.send(SerialSenderMessage::ChangeDirectionPWM(150)).await.unwrap();});},
                                            "s" => {tokio::task::spawn(async move {serial_sender.send(SerialSenderMessage::ChangeMotorPWM(150)).await.unwrap();});},
                                            "d" => {tokio::task::spawn(async move {serial_sender.send(SerialSenderMessage::ChangeDirectionPWM(150)).await.unwrap();});},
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