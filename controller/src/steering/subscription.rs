use std::time::Duration;

use iced::{Event, event};
use iced::widget::{button, center, checkbox, text, Column};
use iced::{stream, window};
use iced::{Center, Element, Fill, Subscription, Task};
use iced::futures::channel::mpsc;
use iced::futures::{SinkExt, Stream};
use tokio::time::{interval, sleep, Instant};
use tokio::{task};
use iced_futures::futures::StreamExt;
use iced::futures::channel::mpsc::Sender;
use csv::Writer;

use crate::constants::{self, INTER_SUBSCRIPTION_CHANNEL_SIZE, STEERING_CAR_MODEL_INTERVAL, STEERING_CAR_STEERING_INTERVAL, STEERING_OBSTACLE_DETECTOR_INTERVAL, STEERING_WALL_TEST_AFTER_BREAK_DURATION, STEERING_WALL_TEST_BRAKE_DURATION, STEERING_WALL_TEST_MIN_SENSOR_VAL, STEERING_WALL_TEST_SPEED_FORWARD, SUBSCRIPTION_STREAM_CHANNEL_SIZE, WALL_TEST_OUTPUT_DIR};
use crate::gui::{IcedMessage, Mode};
use crate::serial::SerialSenderMessage;
use crate::steering::carmodel::CarModel;
use crate::steering::carsteering::{CarSteering, CarSteeringMode};
use crate::steering::obstacle::{ObstacleDetector, UltrasoneSide};

use super::SteeringMessage;

fn steering_worker() -> impl Stream<Item = IcedMessage> {
    stream::channel(SUBSCRIPTION_STREAM_CHANNEL_SIZE, |mut output| async move {
        println!("Steering worker starting...");
        let (sender, mut receiver) = mpsc::channel::<SteeringMessage>(INTER_SUBSCRIPTION_CHANNEL_SIZE);

        if let Err(errmsg) = output.send(IcedMessage::SteeringServiceStarted(sender)).await {
            println!("Failed to send message over output channel in steering worker stream {}", errmsg);
            println!("Steering worker exiting...");
            return;
        }

        let mut serial_sender: Option<Sender<SerialSenderMessage>> = None;
        let mut mode = Mode::default();

        let mut obstacle_detector: Option<ObstacleDetector> = None;
        let mut car_model: Option<CarModel> = None;
        let mut car_steering: Option<CarSteering> = None;
        
        let mut obstacle_detector_interval = interval(Duration::from_millis(STEERING_OBSTACLE_DETECTOR_INTERVAL));
        let mut car_model_interval = interval(Duration::from_millis(STEERING_CAR_MODEL_INTERVAL));
        let mut car_steering_interval = interval(Duration::from_millis(STEERING_CAR_STEERING_INTERVAL));

        let mut wall_test_i: usize = 0;
        let mut walltest_csv_writer = None;
        let mut walltest_start_instant: Instant = Instant::now();
        let mut walltest_breaking_start: Option<Instant> = None;
        let mut walltest_has_breaked: bool = false;

        /*let mut initial_orienting = false;
        let mut initial_orient_pos1 = None;
        let mut initial_orient_pos2 = None;*/

        loop {
            tokio::select! {
                _ = obstacle_detector_interval.tick() => {
                    if obstacle_detector.is_none() {
                        continue;
                    }

                    let obstacle_detector = obstacle_detector.as_ref().unwrap();
                    
                    if let Err(errmsg) = output.send(IcedMessage::UpdatedObstacles(obstacle_detector.predict_obstacle_positions())).await {
                        println!("Failed to send message over output channel in steering worker stream {}", errmsg);
                        println!("Steering worker exiting...");
                        return;
                    }
                }
                _ = car_model_interval.tick() => {
                    if let Some(car_model) = &mut car_model {
                        car_model.update();

                        if let Some(frame) = car_model.get_latest_frame() {
                            //println!("frame: {:?}", frame);
                            if let Err(errmsg) = output.send(IcedMessage::UpdatedCarModelDataFrame(frame)).await {
                                println!("Failed to send message over output channel in steering worker stream {}", errmsg);
                                println!("Steering worker exiting...");
                                return;
                            }
                        }
                    }
                }
                _ = car_steering_interval.tick() => {
                    if car_model.is_none() {
                        continue;
                    }
                    if let Some(cs) = &mut car_steering {
                        let obstacles = if let Some(odt) = &obstacle_detector {
                            Some(odt.predict_obstacle_positions())
                        } else {
                            None
                        };

                        println!("steer");
                        let instructions = cs.steer(car_model.as_ref().unwrap().get_latest_frame(), obstacles);
                        println!("stopsteer");
                        /*if initial_orienting {
                            
                            Some(vec![SerialSenderMessage::ChangeMotorPWM(156), SerialSenderMessage::ChangeDirectionPWM(150)])
                        } else {
                        };*/
                        
                        if instructions.is_none() {
                            mode = Mode::Inactive;
                            car_model = None;
                            car_steering = None;
                            obstacle_detector = None;
                            /*initial_orienting = false;
                            initial_orient_pos1 = None;
                            initial_orient_pos2 = None;*/

                            if let Err(errmsg) = output.send(IcedMessage::ChallengeDone).await {
                                println!("Failed to send message to iced state: {}", errmsg);
                                break;
                            }
                            continue;
                        }
                        for msg in instructions.unwrap().into_iter() {
                            if let Some(ss) = serial_sender.as_mut() {
                                if let Err(errmsg) = ss.send(msg).await  {
                                    println!("Failed to send msg to serial subscriber from steering subscriber: {}", errmsg);
                                    serial_sender = None;
                                }
                            }
                        }
                    }
                }
                received = receiver.next() => {
                    if received.is_none() {
                        break;
                    }
        
                    let received = received.unwrap();
        
                    match received {
                        SteeringMessage::ReceivedSerialSubscriptionSender(serial_sender_received) => {
                            serial_sender = Some(serial_sender_received);
                        },
                        SteeringMessage::ChangedMode(mode_received) => {
                            sleep(Duration::from_secs(1)).await;
                            match mode_received.clone() {
                                Mode::Inactive => {
                                    car_model = None;
                                    car_steering = None;
                                    obstacle_detector = None;
                                    /*initial_orienting = false;
                                    initial_orient_pos1 = None;
                                    initial_orient_pos2 = None;*/
                                },
                                Mode::Manual => {
                                    car_model = Some(CarModel::default());
                                    obstacle_detector = Some(ObstacleDetector::default());
                                },
                                Mode::WallTest => {
                                    println!("performing wall test");
                                    walltest_start_instant = Instant::now();
                                    walltest_breaking_start = None;
                                    walltest_has_breaked = false;
                                    walltest_csv_writer = Some(Writer::from_path(WALL_TEST_OUTPUT_DIR.join(format!("walltest_data_{}.csv", wall_test_i))).unwrap());
                                    wall_test_i += 1;
                                    if let Some(ss) = serial_sender.as_mut() {
                                        if let Err(errmsg) = ss.send(SerialSenderMessage::ChangeMotorPWM(STEERING_WALL_TEST_SPEED_FORWARD)).await  {
                                            println!("Failed to send msg to serial subscriber from steering subscriber: {}", errmsg);
                                            serial_sender = None;
                                        }
                                    }
                                },
                                Mode::PulseRecording => {},
                                Mode::Localisation => {
                                    car_model = Some(CarModel::default());
                                    obstacle_detector = Some(ObstacleDetector::default());
                                },
                                Mode::ChallengeA { target_coords } => {
                                    car_model = Some(CarModel::default());
                                    //initial_orienting = true;
                                    car_steering = Some(CarSteering::new(CarSteeringMode::ChallengeA { target_coords }));
                                },
                                Mode::ChallengeB { target_coords_a, target_coords_b } => {
                                    car_model = Some(CarModel::default());
                                    //initial_orienting = true;
                                    car_steering = Some(CarSteering::new(CarSteeringMode::ChallengeB { target_coords_a, target_coords_b }));
                                },
                                Mode::ChallengeC { target_coords } => {
                                    obstacle_detector = Some(ObstacleDetector::default());
                                    car_model = Some(CarModel::default());
                                    //initial_orienting = true;
                                    car_steering = Some(CarSteering::new(CarSteeringMode::ChallengeC { target_coords }));
                                },
                                Mode::ChallengeD { target_coords } => {
                                    obstacle_detector = Some(ObstacleDetector::default());
                                    car_model = Some(CarModel::default());
                                    //initial_orienting = true;
                                    car_steering = Some(CarSteering::new(CarSteeringMode::ChallengeD { target_coords }));
                                },
                                Mode::FreeChallenge { target_coords } => {
                                    obstacle_detector = Some(ObstacleDetector::default());
                                    car_model = Some(CarModel::default());
                                    //initial_orienting = true;
                                    car_steering = Some(CarSteering::new(CarSteeringMode::FreeChallenge { target_coords }));
                                },
                            }
                            mode = mode_received;
                        }
                        SteeringMessage::UltrasoneDataLeft(dist) | SteeringMessage::UltrasoneDataRight(dist) if (|| if let Mode::WallTest = mode {true} else {false})() => {
                            let elapsed_time = Instant::now() - walltest_start_instant;
                            println!("Ultrasone walltest: dist = {} cm, time = {} ms", dist, elapsed_time.as_millis());
                            walltest_csv_writer.as_mut().unwrap().write_record(&["ultrasone".to_string(), format!("{}", dist), format!("{}", elapsed_time.as_millis())]).unwrap();
                            if dist < STEERING_WALL_TEST_MIN_SENSOR_VAL && walltest_breaking_start.is_none() {
                                walltest_breaking_start = Some(Instant::now());
                                if let Some(ss) = serial_sender.as_mut() {
                                    if let Err(errmsg) = ss.send(SerialSenderMessage::ChangeMotorPWM(135)).await  {
                                        println!("Failed to send msg to serial subscriber from steering subscriber: {}", errmsg);
                                        serial_sender = None;
                                        continue;
                                    }
                                }
                            } else if let Some(breaking_start) = walltest_breaking_start {
                                let breaking_duration = Instant::now() - breaking_start;
                                if !walltest_has_breaked && breaking_duration.as_millis() >= (STEERING_WALL_TEST_BRAKE_DURATION as u128) {
                                    if let Some(ss) = serial_sender.as_mut() {
                                        if let Err(errmsg) = ss.send(SerialSenderMessage::ChangeMotorPWM(150)).await  {
                                            println!("Failed to send msg to serial subscriber from steering subscriber: {}", errmsg);
                                            serial_sender = None;
                                            continue
                                        }
                                        walltest_has_breaked = true;
                                    }
                                }
                                if walltest_has_breaked && breaking_duration.as_millis() >= ((STEERING_WALL_TEST_BRAKE_DURATION + STEERING_WALL_TEST_AFTER_BREAK_DURATION) as u128) {
                                    if let Err(errmsg) = output.send(IcedMessage::ChallengeDone).await {
                                        println!("Failed to send message to iced state: {}", errmsg);
                                        break;
                                    }
                                    walltest_has_breaked = false;
                                    walltest_breaking_start = None;
                                    mode = Mode::Inactive;
                                }
                            }
                        },
                        SteeringMessage::SerialSendConfirmation(message) => {
                            match message {
                                SerialSenderMessage::ChangeMotorPWM(pwm) => {
                                    println!("Changed motor pwm: {}", pwm);
                                    if let Some(car_model) = &mut car_model {
                                        car_model.set_wheel_pwm(pwm);
                                    }
                                    if let Some(car_steering) = &mut car_steering {
                                        car_steering.set_wheel_pwm(pwm);
                                    }
                                },
                                SerialSenderMessage::ChangeDirectionPWM(pwm) => {
                                    println!("Changed steering pwm: {}", pwm);
                                    if let Some(car_model) = &mut car_model {
                                        car_model.set_steering_pwm(pwm);
                                    }
                                    if let Some(car_steering) = &mut car_steering {
                                        car_steering.set_steering_pwm(pwm);
                                    }
                                },
                                SerialSenderMessage::ReceivedSteeringSubscriptionSender(_) |
                                SerialSenderMessage::ChangedMode(_) |
                                SerialSenderMessage::EnableAudio(_) |
                                SerialSenderMessage::ChangeBitFreq(_) |
                                SerialSenderMessage::ChangeAudioCode(_) |
                                SerialSenderMessage::ChangeCarrierFreq(_) |
                                SerialSenderMessage::ChangeRepetitionCounter(_) |
                                SerialSenderMessage::GetStatus(_) => {},
                            }
                        },
                        SteeringMessage::ReceivedNewLocation(location) => {
                            /*if initial_orient_pos1.is_none() || initial_orient_pos2.is_none() {
                                if initial_orient_pos1.is_none() {
                                    initial_orient_pos1 = Some(location);
                                } else {
                                    let dist = CarSteering::pyth_distance(initial_orient_pos1.as_ref().unwrap().position, location.position);
                                    if dist >= 20.0e-2 {
                                        initial_orient_pos2 = Some(location);
                                    }
                                }
                            } else */
                            
                            if let Some(car_model) = &mut car_model {
                                /*if initial_orienting {
                                    initial_orienting = false;
                                    car_model.set_position(initial_orient_pos1.as_ref().unwrap().position);
                                    car_model.set_position(initial_orient_pos2.as_ref().unwrap().position);
                                }*/
                                car_model.set_position(location.position);
                            }
                        },
                        SteeringMessage::VoltageData(volt) if (|| if let Mode::WallTest = mode {true} else {false})() => {
                            let elapsed_time = Instant::now() - walltest_start_instant;
                            println!("Ultrasone walltest: volt = {} v, time = {} ms", volt, elapsed_time.as_millis());
                            walltest_csv_writer.as_mut().unwrap().write_record(&["voltage".to_string(), format!("{:.4}", volt), format!("{}", elapsed_time.as_millis())]).unwrap();
                        },
                        SteeringMessage::UltrasoneDataLeft(dist) => {   
                            if let Some(obstacle_detector) = &mut obstacle_detector {
                                let car_model = car_model.as_ref().unwrap();
                                if let Some(frame) = car_model.get_latest_frame() {
                                    obstacle_detector.set_ultrasone(dist, frame, UltrasoneSide::Left);
                                }
                            }
                        },
                        SteeringMessage::UltrasoneDataRight(dist) => {
                            if let Some(obstacle_detector) = &mut obstacle_detector {
                                let car_model = car_model.as_ref().unwrap();
                                if let Some(frame) = car_model.get_latest_frame() {
                                    obstacle_detector.set_ultrasone(dist, frame, UltrasoneSide::Right);
                                }
                            }
                        },
                        SteeringMessage::VoltageData(voltage) => {
                            if let Some(car_model) = &mut car_model {
                                car_model.set_voltage(voltage);
                            }
                        },
                    }
                }
            }
        }

        println!("Steering worker exiting...");
        
    })
}

pub fn steering_subscriber() -> Subscription<IcedMessage> {
    Subscription::run(steering_worker)
}