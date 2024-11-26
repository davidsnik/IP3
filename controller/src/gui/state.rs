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
use iced::widget::container;
use iced::Event as IcedEvent;
use iced::Length;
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
    pub fn new(arena_width: f32, arena_height: f32, mic1_pos: (f32, f32, f32), mic2_pos: (f32, f32, f32),
    mic3_pos: (f32, f32, f32), mic4_pos: (f32, f32, f32), mic5_pos: (f32, f32, f32)) -> Self {
        IcedState { arena: Arena {
            arena_width, arena_height, mic1_pos, mic2_pos, mic3_pos, mic4_pos, mic5_pos, ..Default::default()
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
        container(canvas(&self.arena).height(800).width(800))
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
    }

    pub fn update(&mut self, message: IcedMessage) -> Task<IcedMessage> {
        match message {
            IcedMessage::SerialServiceStarted(serial_sender) => {
                self.serial_sender = Some(serial_sender);

                let mut serial_sender = self.serial_sender.clone().unwrap();
                
                let obstacle_sender = self.obstacle_sender.clone();
                
                let steering_sender = self.steering_sender.clone();
                let microphone_sender = self.microphone_sender.clone();

                let _spreader_handle = tokio::task::spawn(async move {
                    // Spreading already started subscribers to newly started subscriber
                    if let Some(obstacle_sender) = obstacle_sender {
                        if let Err(errmsg) = serial_sender.send(SerialSenderMessage::ReceivedObstacleSubscriptionSender(obstacle_sender)).await {
                            println!("Failed to spread obstacle sender to serial subscriber: {}", errmsg);
                        }
                    }
                    
                    // Spreading sender to alreade started subscribers
                    if let Some(mut steering_sender) = steering_sender {
                        if let Err(errmsg) = steering_sender.send(SteeringMessage::ReceivedSerialSubscriptionSender(serial_sender.clone())).await {
                            println!("Failed to spread serial sender to steering subscriber: {}", errmsg);
                        }
                    }
                    if let Some(mut microphone_sender) = microphone_sender {
                        if let Err(errmsg) = microphone_sender.send(MicrophoneMessage::ReceivedSerialSubscriptionSender(serial_sender.clone())).await {
                            println!("Failed to spread serial sender to microphone subscriber: {}", errmsg);
                        }
                    }
                    
                });

                Task::none()
            },
            IcedMessage::ObstacleServiceStarted(obstacle_sender) => {
                self.obstacle_sender = Some(obstacle_sender);

                let mut obstacle_sender = self.obstacle_sender.clone().unwrap();
                
                let steering_sender = self.steering_sender.clone();
                
                let serial_sender = self.serial_sender.clone();

                let _spreader_handle = tokio::task::spawn(async move {
                    // Spreading already started subscribers to newly started subscriber
                    if let Some(steering_sender) = steering_sender {
                        if let Err(errmsg) = obstacle_sender.send(ObstacleMessage::ReceivedSteeringSubscriptionSender(steering_sender)).await {
                            println!("Failed to spread steering sender to obstacle subscriber: {}", errmsg);
                        }
                    }
                    
                    // Spreading sender to alreade started subscribers
                    if let Some(mut serial_sender) = serial_sender {
                        if let Err(errmsg) = serial_sender.send(SerialSenderMessage::ReceivedObstacleSubscriptionSender(obstacle_sender.clone())).await {
                            println!("Failed to spread obstacle sender to serial subscriber: {}", errmsg);
                        }
                    }
                    
                });

                Task::none()
            },
            IcedMessage::MicrophoneServiceStarted(microphone_sender) => {
                self.microphone_sender = Some(microphone_sender);

                let mut microphone_sender = self.microphone_sender.clone().unwrap();
                
                let serial_sender = self.serial_sender.clone();
                let localisation_sender = self.localisation_sender.clone();

                let _spreader_handle = tokio::task::spawn(async move {
                    // Spreading already started subscribers to newly started subscriber
                    if let Some(serial_sender) = serial_sender {
                        if let Err(errmsg) = microphone_sender.send(MicrophoneMessage::ReceivedSerialSubscriptionSender(serial_sender)).await {
                            println!("Failed to spread serial sender to microphone subscriber: {}", errmsg);
                        }
                    }
                    if let Some(localisation_sender) = localisation_sender {
                        if let Err(errmsg) = microphone_sender.send(MicrophoneMessage::ReceivedLocalisationSubscriptionSender(localisation_sender)).await {
                            println!("Failed to spread localisation sender to microphone subscriber: {}", errmsg);
                        }
                    }
                    
                });

                Task::none()
            },
            IcedMessage::LocalisationServiceStarted(localisation_sender) => {
                self.localisation_sender = Some(localisation_sender);

                let mut localisation_sender = self.localisation_sender.clone().unwrap();
                
                let steering_sender = self.steering_sender.clone();
                
                let microphone_sender = self.microphone_sender.clone();

                let _spreader_handle = tokio::task::spawn(async move {
                    // Spreading already started subscribers to newly started subscriber
                    if let Some(steering_sender) = steering_sender {
                        if let Err(errmsg) = localisation_sender.send(LocalisationMessage::ReceivedSteeringSubscriptionSender(steering_sender)).await {
                            println!("Failed to spread steering sender to localisation subscriber: {}", errmsg);
                        }
                    }
                    
                    // Spreading sender to alreade started subscribers
                    if let Some(mut microphone_sender) = microphone_sender {
                        if let Err(errmsg) = microphone_sender.send(MicrophoneMessage::ReceivedLocalisationSubscriptionSender(localisation_sender.clone())).await {
                            println!("Failed to spread localisation sender to microphone subscriber subscriber: {}", errmsg);
                        }
                    }                    
                });

                Task::none()
            },
            IcedMessage::SteeringServiceStarted(steering_sender) => {
                self.steering_sender = Some(steering_sender);

                let mut steering_sender = self.steering_sender.clone().unwrap();
                
                let serial_sender = self.serial_sender.clone();
                
                let obstacle_sender = self.obstacle_sender.clone();
                let localisation_sender = self.localisation_sender.clone();

                let _spreader_handle = tokio::task::spawn(async move {
                    // Spreading already started subscribers to newly started subscriber
                    if let Some(serial_sender) = serial_sender {
                        if let Err(errmsg) = steering_sender.send(SteeringMessage::ReceivedSerialSubscriptionSender(serial_sender)).await {
                            println!("Failed to spread serial sender to steering subscriber: {}", errmsg);
                        }
                    }
                    
                    // Spreading sender to alreade started subscribers
                    if let Some(mut obstacle_sender) = obstacle_sender {
                        if let Err(errmsg) = obstacle_sender.send(ObstacleMessage::ReceivedSteeringSubscriptionSender(steering_sender.clone())).await {
                            println!("Failed to spread steering sender to obstacle subscriber: {}", errmsg);
                        }
                    }
                    if let Some(mut localisation_sender) = localisation_sender {
                        if let Err(errmsg) = localisation_sender.send(LocalisationMessage::ReceivedSteeringSubscriptionSender(steering_sender.clone())).await {
                            println!("Failed to spread steering sender to localisation subscriber: {}", errmsg);
                        }
                    }
                    
                });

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