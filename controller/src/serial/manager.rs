use std::{str::FromStr, time::Duration};

use super::message::{SerialPortSenderMessage, SerialPortReceiverMessage};
use tokio::{sync::mpsc::{self, Receiver, Sender}, task::{self, JoinHandle}, time::{self, sleep}};


#[derive(Debug, Default)]
pub struct SerialPortManager {
    is_started: bool,

    serialport_path: String,
    serialport_baudrate: u32,

    serial_worker_handle: Option<JoinHandle<()>>,
    serial_receiver_rx: Option<Receiver<SerialPortReceiverMessage>>,
    serial_sender_tx: Option<Sender<SerialPortSenderMessage>>,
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

    pub async fn recv(&mut self) -> Option<SerialPortReceiverMessage> {
        if !self.is_started {
            self.start().await;
        }

        self.serial_receiver_rx.as_mut().unwrap().recv().await
    }

    pub async fn send(&mut self, message: SerialPortSenderMessage) -> Result<(), mpsc::error::SendError<SerialPortSenderMessage>> {
        if !self.is_started {
            self.start().await;
        }

        self.serial_sender_tx.as_ref().unwrap().send(message).await
    }

    pub async fn start(&mut self) {
        if self.is_started {
            self.stop().await;
        }

        let (serial_receiver_tx, serial_receiver_rx) = mpsc::channel(10);
        let (serial_sender_tx, mut serial_sender_rx) = mpsc::channel::<SerialPortSenderMessage>(10);

        // closed upon drop
        let mut serialport_connection = loop {
            let conn = serialport::new(self.serialport_path.clone(), self.serialport_baudrate).open();
            if conn.is_ok() {
                break conn.unwrap();
            } else {
                println!("Error making serialport connection: {}, reattempting in 3 seconds...", conn.unwrap_err());
                sleep(Duration::from_secs(3)).await;
            }
        };

        let serial_worker_handle = task::spawn(async move {
            let mut recv_interval = time::interval(Duration::from_millis(1000)); // TODO calculate min period (double of minimum required by baudrate?)
        'serial_worker_loop:
            loop {
                let mut recv_buff = Vec::new();
                
                tokio::select! {
                    _ = recv_interval.tick() => {
                        if let Err(errmsg) = serialport_connection.read_to_end(&mut recv_buff) {
                            println!("Error occured while attempting to receive serialport message: {}", errmsg);
                            //break;
                        }

                        let msg = String::from_utf8(recv_buff.clone()).unwrap();
                        serial_receiver_tx.send(SerialPortReceiverMessage::TEMPORARY(msg)).await.unwrap();
                        recv_buff.truncate(0);

                        /*let mut last_delim_i = None;
                        for (i, c) in recv_buff.iter().enumerate() {
                            if c == &b'\n' {
                                let mut word = None;

                                if last_delim_i.is_none() && i != 0 {
                                    word = Some(std::str::from_utf8(&recv_buff[..i]));
                                } else if last_delim_i.as_ref().unwrap() + 1 != i {
                                    word = Some(std::str::from_utf8(&recv_buff[(last_delim_i.as_ref().unwrap() + 1)..i]));
                                }
                                last_delim_i = Some(i);

                                if let Some(Ok(word)) = word {
                                    if let Ok(msg) = SerialPortReceiverMessage::from_str(word) {
                                        if let Err(errmsg) = serial_receiver_tx.send(msg).await {
                                            println!("Error occured while attempting to send SerialPortReceiverMessage: {}", errmsg);
                                            break 'serial_worker_loop;
                                        }
                                    }
                                }
                            }
                        }
                        if let Some(last_delim_i) = last_delim_i {
                            if last_delim_i + 1 < recv_buff.len() {
                                recv_buff = (&recv_buff[last_delim_i + 1..]).to_vec();
                            } else {
                                recv_buff.truncate(0);
                            }
                        }*/                
                    }
                    msg = serial_sender_rx.recv() => {
                        if let Some(msg) = msg {
                            println!("sendingmsg: {}", msg.to_string());
                            if let Err(errmsg) = serialport_connection.write_all(msg.to_string().as_bytes()) {
                                println!("Serialport connection write_all call was interrupted: {}", errmsg);
                                break;
                            }
                            serialport_connection.flush();
                        } else {
                            break;
                        }
                    }
                }
            }
        });

        self.serial_worker_handle = Some(serial_worker_handle);
        self.serial_receiver_rx = Some(serial_receiver_rx);
        self.serial_sender_tx = Some(serial_sender_tx);
        self.is_started = true;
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