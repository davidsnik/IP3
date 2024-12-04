use core::str;
use std::{str::FromStr, time::Duration};

use super::message::{SerialSenderMessage, SerialReceiverMessage};
use tokio::{sync::mpsc::{self, Receiver, Sender}, task::{self, JoinHandle}, time::{self, sleep}};
use crate::{constants::{SERIAL_MANAGER_CHANNEL_SIZE, SERIAL_RECV_INTERVAL, ULTRASONE_REQUEST_INTERVAL, VOLTAGE_REQUEST_INTERVAL}, serial::SerialStatusRequest};


#[derive(Debug, Default)]
pub struct SerialPortManager {
    is_started: bool,

    serialport_path: String,
    serialport_baudrate: u32,

    serial_worker_handle: Option<JoinHandle<()>>,
    serial_receiver_rx: Option<Receiver<SerialReceiverMessage>>,
    serial_sender_tx: Option<Sender<SerialSenderMessage>>,
}

pub enum SendError {
    ChannelError(mpsc::error::SendError<SerialSenderMessage>),
    SerialError(serialport::Error)
}

impl SerialPortManager {
    pub fn new(serialport_path: String, serialport_baudrate: u32) -> Self {
        SerialPortManager {
            is_started: false,
            serialport_path,
            serialport_baudrate,
            ..Default::default()
        }
    }

    pub async fn recv(&mut self) -> Option<SerialReceiverMessage> {
        if !self.is_started {
            if let Err(errmsg) = self.start().await {
                println!("Failed to start serial manager for recv: {}", errmsg);
                return None;
            }
        }

        self.serial_receiver_rx.as_mut().unwrap().recv().await
    }

    pub async fn send(&mut self, message: SerialSenderMessage) -> Result<(), SendError> {
        if !self.is_started {
            if let Err(err) = self.start().await {
                return Err(SendError::SerialError(err));
            }
        }

        match self.serial_sender_tx.as_ref().unwrap().send(message).await {
            Ok(_) => Ok(()),
            Err(err) => Err(SendError::ChannelError(err)),
        }
    }

    pub async fn start(&mut self) -> serialport::Result<()> {
        if self.is_started {
            self.stop().await;
        }

        let (serial_receiver_tx, serial_receiver_rx) = mpsc::channel::<SerialReceiverMessage>(SERIAL_MANAGER_CHANNEL_SIZE);
        let (serial_sender_tx, mut serial_sender_rx) = mpsc::channel::<SerialSenderMessage>(SERIAL_MANAGER_CHANNEL_SIZE);

        // closed upon drop
        let mut serialport_connection = serialport::new(self.serialport_path.clone(), self.serialport_baudrate).open()?;

        sleep(Duration::from_secs(1)).await;

        let serial_worker_handle = task::spawn(async move {
            let mut recv_interval = time::interval(Duration::from_millis(SERIAL_RECV_INTERVAL));
            let mut request_ultrasone_interval = time::interval(Duration::from_millis(ULTRASONE_REQUEST_INTERVAL));
            let mut request_voltage_interval = time::interval(Duration::from_millis(VOLTAGE_REQUEST_INTERVAL));
            let mut overflow_recv_buff = Vec::<u8>::new();
            let mut recv_buff = vec![0; 1000];         
            loop {
                tokio::select! {
                    _ = recv_interval.tick() => {
                        let res = serialport_connection.read(&mut recv_buff);
                        match res {
                            Ok(res) => {
                                if res != 0 {
                                    let received_total = &recv_buff[0..res];
                                    // TODO
                                    for c in received_total {
                                        
                                        // let mut recv_buff = vec![0; 1000];
                                        /*match msg {
                                            Ok(res) => {
                                                serial_receiver_tx.send(res).await.unwrap();
                                            },
                                            Err(_errmsg) => {
                                                println!("Unable to parse received string into SerialPortReceiverMessage. Received str: {:?}", s.as_bytes());
                                            },
                                        }*/
                                    }
                                }
                            },
                            Err(_errmsg) => {
                                //println!("Error occured while attempting to receive serialport message: {}", errmsg);
                                //break;
                                continue; // TODO break on non recoverable error
                            }
                        }         
                    }
                    msg = serial_sender_rx.recv() => {
                        if let Some(msg) = msg {
                            if let Err(errmsg) = serialport_connection.write(msg.to_string().as_bytes()) {
                                println!("Serialport connection write_all call was interrupted: {}", errmsg);
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                    _ = request_ultrasone_interval.tick() => {
                        if let Err(errmsg) = serialport_connection.write(SerialSenderMessage::GetStatus(SerialStatusRequest::UltrasoneDistance).to_string().as_bytes()) {
                            println!("Serialport connection write_all call was interrupted: {}", errmsg);
                            break;
                        }
                    }
                    _ = request_voltage_interval.tick() => {
                        if let Err(errmsg) = serialport_connection.write(SerialSenderMessage::GetStatus(SerialStatusRequest::BatteryVoltage).to_string().as_bytes()) {
                            println!("Serialport connection write_all call was interrupted: {}", errmsg);
                            break;
                        }
                    }
                }

                let _ = serialport_connection.flush();
            }
        });

        self.serial_worker_handle = Some(serial_worker_handle);
        self.serial_receiver_rx = Some(serial_receiver_rx);
        self.serial_sender_tx = Some(serial_sender_tx);
        self.is_started = true;

        Ok(())
    }

    pub async fn stop(&mut self) {
        if !self.is_started {
            return;
        }

        drop(self.serial_sender_tx.take().unwrap());
        self.serial_receiver_rx = None;
        let _ = self.serial_worker_handle.take().unwrap().await;

        self.is_started = false;
    }
}