use iced::{Event, event};
use iced::widget::{button, center, checkbox, text, Column};
use iced::{stream, window};
use iced::{Center, Element, Fill, Subscription, Task};
use iced::futures::channel::mpsc;
use iced::futures::{SinkExt, Stream};
use tokio::{task};
use iced_futures::futures::StreamExt;
use iced::futures::channel::mpsc::Sender;

use crate::serial::manager::SendError;
use crate::serial::SerialReceiverMessage;
use crate::constants::{self, BEACON_AUDIO_CODE, BEACON_BIT_FREQ, BEACON_CARRIER_FREQ, BEACON_REPETITION_COUNTER, INTER_SUBSCRIPTION_CHANNEL_SIZE, SUBSCRIPTION_STREAM_CHANNEL_SIZE};
use crate::gui::{IcedMessage, Mode};
use crate::serial::{SerialPortManager, SerialSenderMessage};
use crate::steering::SteeringMessage;

fn serial_worker() -> impl Stream<Item = IcedMessage> {
    stream::channel(SUBSCRIPTION_STREAM_CHANNEL_SIZE, |mut output| async move {
        println!("Serial worker starting...");
        let (sender, mut receiver) = mpsc::channel::<SerialSenderMessage>(INTER_SUBSCRIPTION_CHANNEL_SIZE);

        if let Err(errmsg) = output.send(IcedMessage::SerialServiceStarted(sender)).await {
            println!("Failed to send message over output channel in serial worker stream {}", errmsg);
            println!("Serial worker exiting...");
            return;
        }

        let mut steering_sender: Option<Sender<SteeringMessage>> = None;
        let mut mode = Mode::default();

        let mut serial_manager = SerialPortManager::new(constants::SERIAL_PORT_PATH.to_string(), constants::SERIAL_BAUDRATE);
        if let Err(errmsg) = serial_manager.start().await {
            println!("Failed to start serial manager: {}", errmsg);
            println!("Serial worker exiting...");
            return;
        }

        // to prevent spam of same values to car
        let mut latest_wheel_pwm = 150;
        let mut latest_steering_pwm = 150;

    'serial_worker:
        loop {
            tokio::select! {
                recv_msg = serial_manager.recv() => {
                    if recv_msg.is_none() {
                        break;
                    } 
                    if steering_sender.is_none() {
                        continue;
                    }

                    let steering_msg = match recv_msg.unwrap() {
                        SerialReceiverMessage::UltrasoneDataLeft(dist) => SteeringMessage::UltrasoneDataLeft(dist),
                        SerialReceiverMessage::UltrasoneDataRight(dist) => SteeringMessage::UltrasoneDataRight(dist),
                        SerialReceiverMessage::VoltageData(voltage) => SteeringMessage::VoltageData(voltage),
                    };

                    if let Err(errmsg) = steering_sender.as_mut().unwrap().send(steering_msg).await {
                        println!("Failed to send message to steering subscription from serial subscription {}", errmsg);
                        steering_sender = None;
                    }

                }

                send_msg = receiver.next() => {
                    if send_msg.is_none() {
                        break;
                    }

                    let send_msg = send_msg.unwrap();

                    let msg_buf = match send_msg {
                        SerialSenderMessage::ReceivedSteeringSubscriptionSender(steering_sender_received) => {
                            steering_sender = Some(steering_sender_received);
                            vec![]
                        },
                        SerialSenderMessage::ChangedMode(mode_received) => {
                            let msg_buf = match mode_received {
                                Mode::Inactive | Mode::Manual | Mode::WallTest => {
                                    vec![
                                        SerialSenderMessage::ChangeDirectionPWM(150),
                                        SerialSenderMessage::ChangeMotorPWM(150),
                                        SerialSenderMessage::EnableAudio(false)
                                    ]
                                },
                                Mode::PulseRecording | Mode::Localisation | Mode::ChallengeA { target_coords: (_, _) } | Mode::ChallengeB { target_coords_a: _, target_coords_b: _ } 
                                | Mode::ChallengeC { target_coords: _ } | Mode::ChallengeD { target_coords: _ } | Mode::FreeChallenge { target_coords: _ } => {
                                    vec![
                                        SerialSenderMessage::ChangeDirectionPWM(150),
                                        SerialSenderMessage::ChangeMotorPWM(150),
                                        SerialSenderMessage::ChangeCarrierFreq(BEACON_CARRIER_FREQ),
                                        SerialSenderMessage::ChangeBitFreq(BEACON_BIT_FREQ),
                                        SerialSenderMessage::ChangeRepetitionCounter(BEACON_REPETITION_COUNTER),
                                        SerialSenderMessage::ChangeAudioCode(BEACON_AUDIO_CODE),
                                        SerialSenderMessage::EnableAudio(true)
                                    ]
                                },
                            };
                            mode = mode_received;
                            msg_buf
                        },

                        SerialSenderMessage::EnableAudio(_) | 
                        SerialSenderMessage::ChangeBitFreq(_) |
                        SerialSenderMessage::ChangeAudioCode(_) |
                        SerialSenderMessage::ChangeDirectionPWM(_) |
                        SerialSenderMessage::ChangeCarrierFreq(_) |
                        SerialSenderMessage::ChangeMotorPWM(_) |
                        SerialSenderMessage::ChangeRepetitionCounter(_) |
                        SerialSenderMessage::GetStatus(_) => {if let Mode::Inactive = mode {vec![]} else {vec![send_msg]}},
                    };

                    for msg in msg_buf {
                        match msg {
                            SerialSenderMessage::ChangeMotorPWM(pwm) => {
                                if pwm == latest_wheel_pwm {
                                    continue;
                                } else {
                                    latest_wheel_pwm = pwm;
                                }
                            },
                            SerialSenderMessage::ChangeDirectionPWM(pwm) => {
                                if pwm == latest_steering_pwm {
                                    continue;
                                } else {
                                    latest_steering_pwm = pwm;
                                }
                            },
                            _ => {}
                        }

                        println!("Sending serial: {:?}", msg);
                        
                        if let Err(err) = serial_manager.send(msg.clone()).await {
                            match err {
                                SendError::ChannelError(errmsg) => {println!("Error occured while attempting to send serial message: {}", errmsg);},
                                SendError::SerialError(errmsg) => {println!("Error occured while attempting to send serial message: {}", errmsg);},
                            }
                            break 'serial_worker;
                        } else if steering_sender.is_some() {
                            if let Err(errmsg) = steering_sender.as_mut().unwrap().send(SteeringMessage::SerialSendConfirmation(msg)).await {
                                println!("Failed to send message to steering subscription from serial subscription {}", errmsg);
                                steering_sender = None;
                            }
                        }
                    }
                }
            }
        }

        println!("Serial worker exiting...");
    })
}

pub fn serial_subscriber() -> Subscription<IcedMessage> {
    Subscription::run(serial_worker)
}