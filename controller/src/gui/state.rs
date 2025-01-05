use std::ops::Index;
use std::str::FromStr;
use std::time::Duration;

use crate::constants::MANUAL_DRIVING_BACKWARD_PWM;
use crate::constants::MANUAL_DRIVING_FORWARD_PWM;
use crate::constants::MANUAL_DRIVING_LEFT_PWM;
use crate::constants::MANUAL_DRIVING_RIGHT_PWM;
use crate::localisation::localisation_subscriber;
use crate::localisation::LocalisationMessage;
use crate::microphone::microphone_subscriber;
use crate::microphone::MicrophoneMessage;
use crate::serial::SerialSenderMessage;
use crate::serial::serial_subscriber;
use crate::steering::steering_subscriber;
use crate::steering::SteeringMessage;

use super::arena::Arena;
use super::message::IcedMessage;
use super::Mode;

use iced::widget::center;
use iced::widget::{pick_list, scrollable};
use iced::widget::text_input;
use iced::widget::text;
use iced::futures::SinkExt;
use iced::widget::container;
use iced::widget::column;
use iced::widget::row;
use iced::widget::Column;
use iced::Event as IcedEvent;
use iced::Length;
use iced::{widget::canvas, widget::button, window, Element, Task};
use iced::Subscription;
use iced::futures::channel::mpsc::Sender;
use iced::keyboard::Event as KeyboardEvent;
use iced::keyboard::Key as KeyboardKey;
use iced_futures::core::SmolStr;
use iced_futures::futures::StreamExt;
use serde::{Deserialize, Serialize};
use tokio::task;
use tokio::time::sleep;
use crate::localisation::localisation_mode::LocalisationMode;

#[derive(Debug, Default)]
pub struct IcedState {
    pub arena: Arena,

    pub serial_sender: Option<Sender<SerialSenderMessage>>,
    pub microphone_sender: Option<Sender<MicrophoneMessage>>,
    pub localisation_sender: Option<Sender<LocalisationMessage>>,
    pub steering_sender: Option<Sender<SteeringMessage>>,

    pub mode: Mode,
    pub challenge_done_popup: Option<Mode>,
    
    pub challenge_a_content: String,
    pub challenge_a_fields: Option<(f64, f64)>,

    pub challenge_b_content: String,
    pub challenge_b_fields: Option<((f64, f64), (f64, f64))>,

    pub challenge_c_content: String,
    pub challenge_c_fields: Option<(f64, f64)>,

    pub challenge_d_content: String,
    pub challenge_d_fields: Option<(f64, f64)>,

    pub free_challenge_content: String,
    pub free_challenge_fields: Option<Vec<(f64, f64)>>,

    pub keys_down: Vec<SmolStr>,

    pub localisation_mode: Option<LocalisationMode>,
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
        subscriptions.push(microphone_subscriber());
        subscriptions.push(localisation_subscriber());
        subscriptions.push(steering_subscriber());

        Subscription::batch(subscriptions)
    }

    pub fn view(&self) -> Element<IcedMessage> {
        if self.challenge_done_popup.is_none() {
            scrollable(row![
                column![
                text(format!("Current Mode: {}", self.mode)),
                text(format!("Location: {:#?}", self.arena.localiser_location)),
                canvas(&self.arena).height(500).width(500),
                button("Exit").on_press(IcedMessage::Exit),
                button("Set mode inactive").on_press(IcedMessage::ChangedMode(Mode::Inactive)),
                button("Set mode manual").on_press(IcedMessage::ChangedMode(Mode::Manual)),
                button("Perform wall test").on_press(IcedMessage::ChangedMode(Mode::WallTest)),
                button("Perform pulse recording").on_press(IcedMessage::ChangedMode(Mode::PulseRecording)),
                button("Set mode localisation").on_press(IcedMessage::ChangedMode(Mode::Localisation)),
                container(column![
                    text_input("Input coords format [x_float, y_float]", &self.challenge_a_content).on_input(|s| IcedMessage::ContentUpdateFieldChallengeA(s)).width(Length::Fixed(500.0)),
                    button("Set mode challenge A").on_press(IcedMessage::ChangedMode((|| {if let Some(challenge_a_fields) = self.challenge_a_fields {Mode::ChallengeA { target_coords: challenge_a_fields }} else {Mode::Inactive}})())),
                ]).padding(10),
                container(column![
                    text_input("Input coords format [[x1_float, y1_float], [x2_float, y2_float]]", &self.challenge_b_content).on_input(|s| IcedMessage::ContentUpdateFieldChallengeB(s)).width(Length::Fixed(500.0)),
                    button("Set mode challenge B").on_press(IcedMessage::ChangedMode((|| {if let Some(challenge_b_fields) = self.challenge_b_fields {Mode::ChallengeB { target_coords_a: challenge_b_fields.0, target_coords_b: challenge_b_fields.1 }} else {Mode::Inactive}})())),
                ]).padding(10),
                container(column![
                    text_input("Input coords format [x_float, y_float]", &self.challenge_c_content).on_input(|s| IcedMessage::ContentUpdateFieldChallengeC(s)).width(Length::Fixed(500.0)),
                    button("Set mode challenge C").on_press(IcedMessage::ChangedMode((|| {if let Some(challenge_c_fields) = self.challenge_c_fields {Mode::ChallengeC { target_coords: challenge_c_fields }} else {Mode::Inactive}})())),
                ]).padding(10),
                container(column![
                    text_input("Input coords format [x_float, y_float]", &self.challenge_d_content).on_input(|s| IcedMessage::ContentUpdateFieldChallengeD(s)).width(Length::Fixed(500.0)),
                    button("Set mode challenge D").on_press(IcedMessage::ChangedMode((|| {if let Some(challenge_d_fields) = self.challenge_d_fields {Mode::ChallengeD { target_coords: challenge_d_fields }} else {Mode::Inactive}})())),
                ]).padding(10),
                container(column![
                    text_input("Input coords format [[x1_float, y1_float], ..., [xn_float, yn_float]]", &self.free_challenge_content).on_input(|s| IcedMessage::ContentUpdateFieldFreeChallenge(s)).width(Length::Fixed(500.0)),
                    button("Set mode Free Challenge").on_press(IcedMessage::ChangedMode((|| {if let Some(free_challenge_fields) = &self.free_challenge_fields {Mode::FreeChallenge { target_coords: free_challenge_fields.clone() }} else {Mode::Inactive}})())),
                ]).padding(10),
                ],
                pick_list(&LocalisationMode::ALL[..], self.localisation_mode.clone(), IcedMessage::ChoseLocalisationMode).placeholder("Select localisation mode...")
            ]).width(Length::Fill).into()
        } else {
            // TODO make popup better looking
            center(text(
                match self.challenge_done_popup.as_ref().unwrap() {
                    Mode::Inactive => format!("Challenge Inactive Done"),
                    Mode::Manual => format!("Challenge Manual Done"),
                    Mode::WallTest => format!("Challenge WallTest Done"),
                    Mode::PulseRecording => format!("Challenge PulseRecording Done"),
                    Mode::Localisation => format!("Challenge Localisation Done"),
                    Mode::ChallengeA { target_coords: _ } => format!("Challenge A Done"),
                    Mode::ChallengeB { target_coords_a: _, target_coords_b: _ } => format!("Challenge B Done"),
                    Mode::ChallengeC { target_coords: _ } => format!("Challenge C Done"),
                    Mode::ChallengeD { target_coords: _ } => format!("Challenge D Done"),
                    Mode::FreeChallenge { target_coords: _ } => format!("Challenge Free Done"),
                }
            ).size(24)).into()
        }
    }

    pub fn update(&mut self, message: IcedMessage) -> Task<IcedMessage> {
        match message {
            IcedMessage::SerialServiceStarted(serial_sender) => {
                self.serial_sender = Some(serial_sender);

                let mut serial_sender = self.serial_sender.clone().unwrap();
                let mode = self.mode.clone();
                
                let steering_sender = self.steering_sender.clone();

                let _spreader_handle = tokio::task::spawn(async move {
                    // Spreading already started subscribers to newly started subscriber
                    if let Some(steering_sender) = steering_sender.clone() {
                        if let Err(errmsg) = serial_sender.send(SerialSenderMessage::ReceivedSteeringSubscriptionSender(steering_sender)).await {
                            println!("Failed to spread steering sender to serial subscriber: {}", errmsg);
                        }
                    }
                    
                    // Spreading sender to alreade started subscribers
                    if let Some(mut steering_sender) = steering_sender {
                        if let Err(errmsg) = steering_sender.send(SteeringMessage::ReceivedSerialSubscriptionSender(serial_sender.clone())).await {
                            println!("Failed to spread serial sender to steering subscriber: {}", errmsg);
                        }
                    }

                    if let Err(errmsg) = serial_sender.send(SerialSenderMessage::ChangedMode(mode.clone())).await {
                        println!("Failed to change mode of serial subscriber: {}", errmsg);
                    }
                });

                Task::none()
            },

            IcedMessage::MicrophoneServiceStarted(microphone_sender) => {
                self.microphone_sender = Some(microphone_sender);

                let mut microphone_sender = self.microphone_sender.clone().unwrap();
                let mode = self.mode.clone();
                
                let localisation_sender = self.localisation_sender.clone();

                let _spreader_handle = tokio::task::spawn(async move {
                    // Spreading already started subscribers to newly started subscriber
                    if let Some(localisation_sender) = localisation_sender {
                        if let Err(errmsg) = microphone_sender.send(MicrophoneMessage::ReceivedLocalisationSubscriptionSender(localisation_sender)).await {
                            println!("Failed to spread localisation sender to microphone subscriber: {}", errmsg);
                        }
                    }

                    if let Err(errmsg) = microphone_sender.send(MicrophoneMessage::ChangedMode(mode.clone())).await {
                        println!("Failed to change mode of microphone subscriber: {}", errmsg);
                    }
                });

                Task::none()
            },
            IcedMessage::LocalisationServiceStarted(localisation_sender) => {
                self.localisation_sender = Some(localisation_sender);

                let mut localisation_sender = self.localisation_sender.clone().unwrap();
                let mode = self.mode.clone();
                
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

                    if let Err(errmsg) = localisation_sender.send(LocalisationMessage::ChangedMode(mode.clone())).await {
                        println!("Failed to change mode of localisation subscriber: {}", errmsg);
                    }           
                });

                Task::none()
            },
            IcedMessage::SteeringServiceStarted(steering_sender) => {
                self.steering_sender = Some(steering_sender);

                let mut steering_sender = self.steering_sender.clone().unwrap();
                let mode = self.mode.clone();
                
                let serial_sender = self.serial_sender.clone();
                let localisation_sender = self.localisation_sender.clone();

                let _spreader_handle = tokio::task::spawn(async move {
                    // Spreading already started subscribers to newly started subscriber
                    if let Some(serial_sender) = serial_sender.clone() {
                        if let Err(errmsg) = steering_sender.send(SteeringMessage::ReceivedSerialSubscriptionSender(serial_sender)).await {
                            println!("Failed to spread serial sender to steering subscriber: {}", errmsg);
                        }
                    }
                    
                    // Spreading sender to alreade started subscribers
                    if let Some(mut serial_sender) = serial_sender {
                        if let Err(errmsg) = serial_sender.send(SerialSenderMessage::ReceivedSteeringSubscriptionSender(steering_sender.clone())).await {
                            println!("Failed to spread steering sender to serial subscriber: {}", errmsg);
                        }
                    }
                    if let Some(mut localisation_sender) = localisation_sender {
                        if let Err(errmsg) = localisation_sender.send(LocalisationMessage::ReceivedSteeringSubscriptionSender(steering_sender.clone())).await {
                            println!("Failed to spread steering sender to localisation subscriber: {}", errmsg);
                        }
                    }

                    if let Err(errmsg) = steering_sender.send(SteeringMessage::ChangedMode(mode.clone())).await {
                        println!("Failed to change mode of steering subscriber: {}", errmsg);
                    }                    
                });

                Task::none()
            },
            IcedMessage::ContentUpdateFieldChallengeA(s) => {
                self.challenge_a_content = s;

                if self.challenge_a_content.len() == 0 {
                    self.challenge_a_fields = None;
                } else if let Ok(coords) = serde_json::from_str(&self.challenge_a_content) {
                    self.challenge_a_fields = Some(coords);
                } else {
                    self.challenge_a_fields = None;
                }

                Task::none()
            },
            IcedMessage::ContentUpdateFieldChallengeB(s) => {
                self.challenge_b_content = s;

                if self.challenge_b_content.len() == 0 {
                    self.challenge_b_fields = None;
                } else if let Ok(coords) = serde_json::from_str(&self.challenge_b_content) {
                    self.challenge_b_fields = Some(coords);
                } else {
                    self.challenge_b_fields = None;
                }

                Task::none()
            },
            IcedMessage::ContentUpdateFieldChallengeC(s) => {
                self.challenge_c_content = s;

                if self.challenge_c_content.len() == 0 {
                    self.challenge_c_fields = None;
                } else if let Ok(coords) = serde_json::from_str(&self.challenge_c_content) {
                    self.challenge_c_fields = Some(coords);
                } else {
                    self.challenge_c_fields = None;
                }

                Task::none()
            },
            IcedMessage::ContentUpdateFieldChallengeD(s) => {
                self.challenge_d_content = s;

                if self.challenge_d_content.len() == 0 {
                    self.challenge_d_fields = None;
                } else if let Ok(coords) = serde_json::from_str(&self.challenge_d_content) {
                    self.challenge_d_fields = Some(coords);
                } else {
                    self.challenge_d_fields = None;
                }

                Task::none()
            },
            IcedMessage::ContentUpdateFieldFreeChallenge(s) => {
                self.free_challenge_content = s;

                if self.free_challenge_content.len() == 0 {
                    self.free_challenge_fields = None;
                } else if let Ok(coords) = serde_json::from_str(&self.free_challenge_content) {
                    self.free_challenge_fields = Some(coords);
                } else {
                    self.free_challenge_fields = None;
                }

                Task::none()
            },
            IcedMessage::ChangedMode(mode) => {
                let serial_sender = self.serial_sender.clone();
                let microphone_sender = self.microphone_sender.clone();
                let localisation_sender = self.localisation_sender.clone();
                let steering_sender = self.steering_sender.clone();
                let mode_clone = mode.clone();

                let _mode_changer_handle = tokio::task::spawn(async move {
                    if let Some(mut serial_sender) = serial_sender {
                        if let Err(errmsg) = serial_sender.send(SerialSenderMessage::ChangedMode(mode.clone())).await {
                            println!("Failed to change mode of serial subscriber: {}", errmsg);
                        }
                    }
                    if let Some(mut microphone_sender) = microphone_sender {
                        if let Err(errmsg) = microphone_sender.send(MicrophoneMessage::ChangedMode(mode.clone())).await {
                            println!("Failed to change mode of microphone subscriber: {}", errmsg);
                        }
                    }
                    if let Some(mut localisation_sender) = localisation_sender {
                        if let Err(errmsg) = localisation_sender.send(LocalisationMessage::ChangedMode(mode.clone())).await {
                            println!("Failed to change mode of localisation subscriber: {}", errmsg);
                        }
                    }
                    if let Some(mut steering_sender) = steering_sender {
                        if let Err(errmsg) = steering_sender.send(SteeringMessage::ChangedMode(mode.clone())).await {
                            println!("Failed to change mode of steering subscriber: {}", errmsg);
                        }
                    }
                });

                self.mode = mode_clone.clone();
                self.arena.set_mode(mode_clone);
                
                Task::none()
            },
            IcedMessage::ChallengeDone => {
                self.challenge_done_popup = Some(self.mode.clone());
                let _ = self.update(IcedMessage::ChangedMode(Mode::default()));
                Task::future(async move {
                    sleep(Duration::from_secs(3)).await;
                    IcedMessage::RemovePopup
                }) // TODO test if this is how it works
            },
            IcedMessage::RemovePopup => {
                self.challenge_done_popup = None;
                Task::none()
            },
            IcedMessage::UpdatedLocaliserLocation(localiser_location) => {
                self.arena.localiser_location = Some(localiser_location);
                Task::none()
            },
            IcedMessage::UpdatedCarModelDataFrame(frame) => {
                self.arena.car_model_data_frame = Some(frame);
                Task::none()
            },
            IcedMessage::UpdatedObstacles(obs) => {
                self.arena.obstacles = Some(obs);
                Task::none()
            },
            IcedMessage::ChoseLocalisationMode(localisation_mode) => {
                self.localisation_mode = Some(localisation_mode.clone());
                let localisation_sender = self.localisation_sender.clone();
                let _localisation_mode_sender = tokio::task::spawn(async move {
                if let Some(mut localisation_sender) = localisation_sender {
                    if let Err(errmsg) = localisation_sender.send(LocalisationMessage::ChangedLocalisationMode(localisation_mode)).await {
                        println!("Failed to send new localisation mode to localiser: {}", errmsg);
                    }}
                });
                Task::none()
            },
            IcedMessage::IcedEventOccured(iced_event) => {
                match iced_event {
                    IcedEvent::Keyboard(keyboard_event) => {
                        if self.serial_sender.is_none() {
                            return Task::none();
                        }

                        match self.mode {
                            Mode::Manual | Mode::PulseRecording | Mode::Localisation => {},
                            Mode::Inactive | Mode::WallTest | Mode::ChallengeA { target_coords: (_, _) } 
                            | Mode::ChallengeB { target_coords_a: _, target_coords_b: _ } 
                            | Mode::ChallengeC { target_coords: _ } | Mode::ChallengeD { target_coords: _ } 
                            | Mode::FreeChallenge { target_coords: _ } => {return Task::none();},
                        }

                        let mut serial_sender = self.serial_sender.as_ref().unwrap().clone();
                        match keyboard_event {
                            KeyboardEvent::KeyPressed { key, modified_key, physical_key, location, modifiers, text } => {
                                match key {
                                    KeyboardKey::Character(c) => {
                                        if !self.keys_down.contains(&c) {
                                            //println!("{}", c.as_str());
                                            match c.as_str() {
                                                "w" => {tokio::task::spawn(async move {serial_sender.send(SerialSenderMessage::ChangeMotorPWM(MANUAL_DRIVING_FORWARD_PWM)).await.unwrap();});},
                                                "a" => {tokio::task::spawn(async move {serial_sender.send(SerialSenderMessage::ChangeDirectionPWM(MANUAL_DRIVING_LEFT_PWM)).await.unwrap();});},
                                                "s" => {tokio::task::spawn(async move {serial_sender.send(SerialSenderMessage::ChangeMotorPWM(MANUAL_DRIVING_BACKWARD_PWM)).await.unwrap();});},
                                                "d" => {tokio::task::spawn(async move {serial_sender.send(SerialSenderMessage::ChangeDirectionPWM(MANUAL_DRIVING_RIGHT_PWM)).await.unwrap();});},
                                                _ => {},
                                            }
                                            self.keys_down.push(c);
                                        }
                                    },
                                    _ => {},
                                }
                            },
                            KeyboardEvent::KeyReleased { key, location, modifiers } => {
                                match key {
                                    KeyboardKey::Character(c) => {
                                        if self.keys_down.contains(&c) {
                                            //println!("{}", c.as_str());
                                            match c.as_str() {
                                                "w" => {tokio::task::spawn(async move {serial_sender.send(SerialSenderMessage::ChangeMotorPWM(150)).await.unwrap();});},
                                                "a" => {tokio::task::spawn(async move {serial_sender.send(SerialSenderMessage::ChangeDirectionPWM(150)).await.unwrap();});},
                                                "s" => {tokio::task::spawn(async move {serial_sender.send(SerialSenderMessage::ChangeMotorPWM(150)).await.unwrap();});},
                                                "d" => {tokio::task::spawn(async move {serial_sender.send(SerialSenderMessage::ChangeDirectionPWM(150)).await.unwrap();});},
                                                _ => {},
                                            }
                                            self.keys_down.remove(self.keys_down.iter().position(|a| *a == c).unwrap());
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