use core::str;
use std::{str::FromStr, time::Duration};

use super::message::{SerialSenderMessage, SerialReceiverMessage};
use tokio::{sync::mpsc::{self, Receiver, Sender}, task::{self, JoinHandle}, time::{self, sleep}};
use crate::{constants::{SERIAL_MANAGER_CHANNEL_SIZE, SERIAL_RECV_INTERVAL, SERIAL_REQUEST_MIN_INTERVAL, ULTRASONE_REQUEST_INTERVAL, VOLTAGE_REQUEST_INTERVAL}, serial::SerialStatusRequest};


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
            let mut request_min_interval = time::interval(Duration::from_millis(SERIAL_REQUEST_MIN_INTERVAL));

            let mut recv_buff = vec![0; 1000];                
            let mut prev_remaining_len: usize = 0;
            loop {
                tokio::select! {
                    _ = recv_interval.tick() => {
                        const END_OF_TRANSMISSION_CODE: u8 = 4;
                        const NEWLINE_CODE: u8 = 10;

                        let res = serialport_connection.read(&mut recv_buff[prev_remaining_len..]);

                        if let Err(errmsg) = res {
                            // TODO fix error handling
                            //println!("Error occured while attempting to receive serialport message: {}", errmsg);
                            //break;
                            continue;
                        }

                        let res = res.unwrap();

                        if res == 0 {
                            continue;
                        }

                        let read_len = res+prev_remaining_len;

                        if read_len >= recv_buff.len() {
                            println!("Serial recv buffer overflowed. Clearing buffer...");
                            prev_remaining_len = 0;
                            continue;
                        }

                        let received_bytes = &recv_buff[..read_len];

                        let mut last_eot_i = None;
                        for (i, &b) in received_bytes.iter().enumerate().rev() {
                            if b == END_OF_TRANSMISSION_CODE {
                                last_eot_i = Some(i);
                                break;
                            }
                        }

                        if last_eot_i.is_none() {
                            prev_remaining_len = read_len;
                            continue;
                        }
                        let transmissions_len = last_eot_i.unwrap() + 1;

                        for transmission in (&recv_buff[..transmissions_len]).split(|&b| b == END_OF_TRANSMISSION_CODE).filter(|t| t.len() != 0) {
                            for msg in transmission.split(|&b| b == NEWLINE_CODE)
                                .filter_map(|m| {if m.len() == 0 {None} else {Some(String::from_utf8(m.to_vec()))}})
                                .filter_map(|s| {if let Err(errmsg) = s {println!("Failed to parse received msg to utf8: {}", errmsg); None} else {Some(s.unwrap())}})
                                .map(|s| (SerialReceiverMessage::from_str(&s), s))
                                .filter_map(|(msg, s)| {if let Err(_errmsg) = msg {println!("Failed to parse string to receiver msg: {}", s); None} else {Some(msg.unwrap())}}) {

                                if let Err(errmsg) = serial_receiver_tx.send(msg).await {
                                    println!("Failed to send message to serial manager from receiver: {}", errmsg);
                                    return;
                                }
                            }
                        }

                        let remaining_len = read_len - transmissions_len;
                        prev_remaining_len = remaining_len;   
                        if remaining_len != 0 {
                            for i in 0..remaining_len {
                                recv_buff[i] = recv_buff[i+remaining_len];
                            }   
                        }
                    }
                    msg = serial_sender_rx.recv() => {
                        if let Some(msg) = msg {
                            if let Err(errmsg) = serialport_connection.write(&msg.to_bytes()) {
                                println!("Serialport connection write call was interrupted: {}", errmsg);
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                    _ = request_ultrasone_interval.tick() => {
                        request_min_interval.tick().await;
                        if let Err(errmsg) = serialport_connection.write(&SerialSenderMessage::GetStatus(SerialStatusRequest::UltrasoneDistance).to_bytes()) {
                            println!("Serialport connection write call was interrupted: {}", errmsg);
                            break;
                        }
                    }
                    _ = request_voltage_interval.tick() => {
                        request_min_interval.tick().await;
                        if let Err(errmsg) = serialport_connection.write(&SerialSenderMessage::GetStatus(SerialStatusRequest::BatteryVoltage).to_bytes()) {
                            println!("Serialport connection write call was interrupted: {}", errmsg);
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