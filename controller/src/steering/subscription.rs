use std::time::Duration;

use iced::{Event, event};
use iced::widget::{button, center, checkbox, text, Column};
use iced::{stream, window};
use iced::{Center, Element, Fill, Subscription, Task};
use iced::futures::channel::mpsc;
use iced::futures::{SinkExt, Stream};
use tokio::time::{sleep, Instant};
use tokio::{task};
use iced_futures::futures::StreamExt;
use iced::futures::channel::mpsc::Sender;
use csv::Writer;

use crate::constants::{self, INTER_SUBSCRIPTION_CHANNEL_SIZE, STEERING_WALL_TEST_BRAKE_DURATION, STEERING_WALL_TEST_MIN_SENSOR_VAL, STEERING_WALL_TEST_SPEED_FORWARD, SUBSCRIPTION_STREAM_CHANNEL_SIZE, WALL_TEST_OUTPUT_DIR};
use crate::gui::{IcedMessage, Mode};
use crate::localisation::location::Location;
use crate::serial::SerialSenderMessage;
use crate::steering::CarModel;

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
        //let mut left_sensor = Vec::new();
        //let mut right_sensor = Vec::new();
        //let mut car_model_interval = interval(Duration::from_millis(STEERING_CAR_MODEL_UPDATE_INTERVAL));
        //let mut car_model = CarModel::from_location(Location::from_x_y_and_error(START_LOCATION_X, START_LOCATION_Y, 0.0));

        let mut wall_test_i: usize = 0;
        let mut walltest_csv_writer = None;
        let mut walltest_start_instant: Instant = Instant::now();
        loop {
            tokio::select! {
                _ = car_model_interval.tick() => {
                    car_model.update();
                }
                // received = receiver.next() => {
                //     if received.is_none() {
                //         break;
                //     }
        
                //     let received = received.unwrap();
        
                //     match mode {
                //         Mode::Inactive | Mode::Manual => {continue;},
                //         Mode::WallTest | Mode::Localisation | Mode::ChallengeA { target_coords: (_, _) } => {},
                //     }
        
                //     right_sensor.insert(right);
                //     if right_sensor > STEERING_ULTRASONE_BUFFER_SIZE {
                //         right_sensor.pop();
                //     }
                    
                //     left_sensor.sort();
                //     right_sensor.sort();
        
                //     let mut left_median = 0.0;
                //     let mut right_median = 0.0;
        
                //     if STEERING_ULTRASONE_BUFFER_SIZE % 2 == 0 {
                //         left_median = Some((left_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2 - 1] as f64 + left_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2 - 1] as f64) / 2.0);
                //         right_median = Some((right_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2 - 1] as f64 + right_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2 - 1] as f64) / 2.0);
                //     } else {
                //         left_median = Some(left_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2] as f64);
                //         right_median = Some(right_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2] as f64);
                //     }
        
                //     let mut sensor_data = Vec::new(left_median, right_median);*/
        
                //     match received {
                //         SteeringMessage::ReceivedSerialSubscriptionSender(serial_sender_received) => {
                //             serial_sender = Some(serial_sender_received);
                //         },
                //         SteeringMessage::ChangedMode(mode_received) => {
                //             sleep(Duration::from_secs(1)).await;
                //             if let Mode::WallTest = mode_received {
                //                 if let Some(ss) = serial_sender.as_mut() {
                //                     if let Err(errmsg) = ss.send(SerialSenderMessage::ChangeMotorPWM(165)).await  {
                //                         println!("Failed to send msg to serial subscriber from steering subscriber: {}", errmsg);
                //                         serial_sender = None;
                //                     }
                //                 }
                //             } 
                //             mode = mode_received;
                //         }
                //         SteeringMessage::ReceivedNewLocation(location) => {
                //             car_model.new_location_received(location);
                //             // println!("Estimate x: {}\n Estimate y: {}\n Error: {}", location.position.0, location.position.1, location.error)
                //         }
                //         SteeringMessage::UltrasoneDataLeft(dist) | SteeringMessage::UltrasoneDataRight(dist) if (|| if let Mode::WallTest = mode {true} else {false})() => {
                //             if dist < STEERING_WALL_TEST_MIN_SENSOR_VAL {
                //                 if let Some(ss) = serial_sender.as_mut() {
                //                     if let Err(errmsg) = ss.send(SerialSenderMessage::ChangeMotorPWM(135)).await  {
                //                         println!("Failed to send msg to serial subscriber from steering subscriber: {}", errmsg);
                //                         serial_sender = None;
                //                         continue;
                //                     }
                //                     sleep(Duration::from_millis(STEERING_WALL_TEST_BRAKE_DURATION)).await;
                //                     if let Err(errmsg) = ss.send(SerialSenderMessage::ChangeMotorPWM(150)).await  {
                //                         println!("Failed to send msg to serial subscriber from steering subscriber: {}", errmsg);
                //                         serial_sender = None;
                //                         continue
                //                     }
                //                     if let Err(errmsg) = output.send(IcedMessage::ChallengeDone).await {
                //                         println!("Failed to send message to iced state: {}", errmsg);
                //                         break;
                //                     }
                //                     mode = Mode::Inactive;
                //                 }
                //             }
                //         },
                //         SteeringMessage::UltrasoneDataLeft(dist) => {   
                //             left_sensor.insert(0, dist);
                //             if left_sensor > STEERING_ULTRASONE_BUFFER_SIZE {
                //                 left_sensor.pop();
                //             }
        
                //             left_sensor.sort();
                //             let mut left_median = 0.0;
        
                //             if STEERING_ULTRASONE_BUFFER_SIZE % 2 == 0 {
                //                 left_median = Some((left_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2 - 1] as f64 + left_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2 - 1] as f64) / 2.0);
                //             }
                //             else {
                //                 left_median = Some(left_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2] as f64);
                //             }
                //             // TODO
                //         },
                //         SteeringMessage::UltrasoneDataRight(dist) => {
                //             right_sensor.insert(0, dist);
                //             if right_sensor > STEERING_ULTRASONE_BUFFER_SIZE {
                //                 right_sensor.pop();
                //             }
        
                //             right_sensor.sort();
                //             let mut left_median = 0.0;
        
                //             if STEERING_ULTRASONE_BUFFER_SIZE % 2 == 0 {
                //                 left_median = Some((right_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2 - 1] as f64 + right_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2 - 1] as f64) / 2.0);
                //             }
                //             else {
                //                 left_median = Some(right_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2] as f64);
                //             }*/
                //             // TODO
                //         },
                //         SteeringMessage::VoltageData(voltage) => {
                //             // TODO
                //         },
                //     }
                // }
            // let received = receiver.next().await;
            // if received.is_none() {
            //     break;
            // }

            // let received = received.unwrap();

            received = receiver.next().await {

                right_sensor.insert(right);
                if right_sensor > STEERING_ULTRASONE_BUFFER_SIZE {
                    right_sensor.pop();
                }
                
                left_sensor.sort();
                right_sensor.sort();

                let mut left_median = 0.0;
                let mut right_median = 0.0;

                if STEERING_ULTRASONE_BUFFER_SIZE % 2 == 0 {
                    left_median = Some((left_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2 - 1] as f64 + left_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2 - 1] as f64) / 2.0);
                    right_median = Some((right_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2 - 1] as f64 + right_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2 - 1] as f64) / 2.0);
                } else {
                    left_median = Some(left_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2] as f64);
                    right_median = Some(right_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2] as f64);
                }

                let mut sensor_data = Vec::new(left_median, right_median);*/

                match received {
                    SteeringMessage::ReceivedSerialSubscriptionSender(serial_sender_received) => {
                        serial_sender = Some(serial_sender_received);
                    },
                    SteeringMessage::ChangedMode(mode_received) => {
                        sleep(Duration::from_secs(1)).await;
                        if let Mode::WallTest = mode_received {
                            println!("performing wall test");
                            walltest_start_instant = Instant::now();
                            walltest_csv_writer = Some(Writer::from_path(WALL_TEST_OUTPUT_DIR.join(format!("walltest_data_{}.csv", wall_test_i))).unwrap());
                            wall_test_i += 1;
                            if let Some(ss) = serial_sender.as_mut() {
                                if let Err(errmsg) = ss.send(SerialSenderMessage::ChangeMotorPWM(STEERING_WALL_TEST_SPEED_FORWARD)).await  {
                                    println!("Failed to send msg to serial subscriber from steering subscriber: {}", errmsg);
                                    serial_sender = None;
                                }
                            }
                        } 
                        mode = mode_received;
                    }
                    SteeringMessage::ReceivedNewLocation(location) => {
                        // TODO
                        //println!("Estimate x: {}\n Estimate y: {}\n Error: {}", location.position.0, location.position.1, location.error)
                    }
                    SteeringMessage::UltrasoneDataLeft(dist) | SteeringMessage::UltrasoneDataRight(dist) if (|| if let Mode::WallTest = mode {true} else {false})() => {
                        let elapsed_time = Instant::now() - walltest_start_instant;
                        println!("Ultrasone walltest: dist = {} cm, time = {} ms", dist, elapsed_time.as_millis());
                        walltest_csv_writer.as_mut().unwrap().write_record(&["ultrasone".to_string(), format!("{}", dist), format!("{}", elapsed_time.as_millis())]).unwrap();
                        if dist < STEERING_WALL_TEST_MIN_SENSOR_VAL {
                            if let Some(ss) = serial_sender.as_mut() {
                                if let Err(errmsg) = ss.send(SerialSenderMessage::ChangeMotorPWM(135)).await  {
                                    println!("Failed to send msg to serial subscriber from steering subscriber: {}", errmsg);
                                    serial_sender = None;
                                    continue;
                                }
                                sleep(Duration::from_millis(STEERING_WALL_TEST_BRAKE_DURATION)).await;
                                if let Err(errmsg) = ss.send(SerialSenderMessage::ChangeMotorPWM(150)).await  {
                                    println!("Failed to send msg to serial subscriber from steering subscriber: {}", errmsg);
                                    serial_sender = None;
                                    continue
                                }
                                if let Err(errmsg) = output.send(IcedMessage::ChallengeDone).await {
                                    println!("Failed to send message to iced state: {}", errmsg);
                                    break;
                                }
                                mode = Mode::Inactive;
                            }
                        }
                    },
                    SteeringMessage::VoltageData(volt) if (|| if let Mode::WallTest = mode {true} else {false})() => {
                        let elapsed_time = Instant::now() - walltest_start_instant;
                        println!("Ultrasone walltest: volt = {} v, time = {} ms", volt, elapsed_time.as_millis());
                        walltest_csv_writer.as_mut().unwrap().write_record(&["voltage".to_string(), format!("{:.4}", volt), format!("{}", elapsed_time.as_millis())]).unwrap();
                    },
                    SteeringMessage::UltrasoneDataLeft(dist) => {   
                        left_sensor.insert(0, dist);
                        if left_sensor > STEERING_ULTRASONE_BUFFER_SIZE {
                            left_sensor.pop();
                        }

                        left_sensor.sort();
                        let mut left_median = 0.0;

                        if STEERING_ULTRASONE_BUFFER_SIZE % 2 == 0 {
                            left_median = Some((left_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2 - 1] as f64 + left_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2 - 1] as f64) / 2.0);
                        }
                        else {
                            left_median = Some(left_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2] as f64);
                        }
                        // TODO
                    },
                    SteeringMessage::UltrasoneDataRight(dist) => {
                        right_sensor.insert(0, dist);
                        if right_sensor > STEERING_ULTRASONE_BUFFER_SIZE {
                            right_sensor.pop();
                        }

                        right_sensor.sort();
                        let mut left_median = 0.0;

                        if STEERING_ULTRASONE_BUFFER_SIZE % 2 == 0 {
                            left_median = Some((right_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2 - 1] as f64 + right_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2 - 1] as f64) / 2.0);
                        }
                        else {
                            left_median = Some(right_sensor[STEERING_ULTRASONE_BUFFER_SIZE / 2] as f64);
                        }
                        // TODO
                    },
                    SteeringMessage::VoltageData(voltage) => {
                        // TODO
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
