use std::str::FromStr;
use std::string::ToString;
use iced::futures::channel::mpsc::Sender;

use byteorder::{BigEndian, WriteBytesExt};

use crate::{gui::Mode, steering::SteeringMessage};

#[derive(Debug, Clone)]
pub enum SerialReceiverMessage {
    UltrasoneDataLeft(u16),
    UltrasoneDataRight(u16),
    VoltageData(f32)
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParseSerialReceiverMessageError;

impl FromStr for SerialReceiverMessage {
    type Err = ParseSerialReceiverMessageError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        //println!("received bytes: {:?}", s.as_bytes());
        if s.starts_with("USL") {
            if s.len() <= 3 {
                println!("Received message unexpected length");
                return Err(ParseSerialReceiverMessageError);
            }
            match u16::from_str(&s[3..]) {
                Ok(dist) => {
                    Ok(SerialReceiverMessage::UltrasoneDataLeft(dist))
                },
                Err(errmsg) => {
                    println!("Failed to parse sensor left distance to u16: {}", errmsg);
                    Err(ParseSerialReceiverMessageError)
                },
            }
        } else if s.starts_with("USR") {
            if s.len() <= 3 {
                println!("Received message unexpected length");
                return Err(ParseSerialReceiverMessageError);
            }
            match u16::from_str(&s[3..]) {
                Ok(dist) => {
                    Ok(SerialReceiverMessage::UltrasoneDataRight(dist))
                },
                Err(errmsg) => {
                    println!("Failed to parse sensor right distance to u16: {}", errmsg);
                    Err(ParseSerialReceiverMessageError)
                },
            }
        } else if s.starts_with("VBATT") {
            if s.len() <= 5 {
                println!("Received message unexpected length");
                return Err(ParseSerialReceiverMessageError);
            }
            match f32::from_str(&s[5..(s.len()-1)]) {
                Ok(voltage) => {
                    Ok(SerialReceiverMessage::VoltageData(voltage))
                },
                Err(errmsg) => {
                    println!("Failed to parse battery voltage to f32: {}", errmsg);
                    Err(ParseSerialReceiverMessageError)
                },
            }
        } else {
            Err(ParseSerialReceiverMessageError)
        }
    }
}


#[derive(Debug, Clone)]
pub enum SerialStatusRequest {
    BatteryVoltage,
    UltrasoneDistance,
}


#[derive(Debug, Clone)]
pub enum SerialSenderMessage { // See KITT datasheet for more details
    ReceivedSteeringSubscriptionSender(Sender<SteeringMessage>),
    ChangedMode(Mode),

    EnableAudio(bool), // true (1) enabled. false (0) disabled.
    ChangeBitFreq(u16), // Default value: 5000 Hz
    ChangeAudioCode(u32), // Default value: 0
    ChangeDirectionPWM(u8), // Default value 150
    ChangeCarrierFreq(u16), // Default value: 15000 Hz
    ChangeMotorPWM(u8), // Default value: 150
    ChangeRepetitionCounter(u16), // Default value: 25000 Hz
    GetStatus(SerialStatusRequest),
}

impl SerialSenderMessage {
    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            SerialSenderMessage::EnableAudio(status) => {
                format!("A{}\n", if *status {1} else {0}).into()
            },
            SerialSenderMessage::ChangeBitFreq(freq) => {
                let mut buf = vec![];
                buf.write_u16::<BigEndian>(*freq).unwrap();
                vec!['B' as u8, buf[0], buf[1], '\n' as u8]
            },
            SerialSenderMessage::ChangeAudioCode(code) => {
                let mut buf = vec![];
                buf.write_u32::<BigEndian>(*code).unwrap();
                vec!['C' as u8, buf[0], buf[1], buf[2], buf[3], '\n' as u8]
            },
            SerialSenderMessage::ChangeDirectionPWM(val) => {
                format!("D{}\n", val).into()
            },
            SerialSenderMessage::ChangeCarrierFreq(freq) => {
                let mut buf = vec![];
                buf.write_u16::<BigEndian>(*freq).unwrap();
                vec!['F' as u8, buf[0], buf[1], '\n' as u8]
            },
            SerialSenderMessage::ChangeMotorPWM(val) => {
                format!("M{}\n", val).into()
            },
            SerialSenderMessage::ChangeRepetitionCounter(val) => {
                let mut buf = vec![];
                buf.write_u16::<BigEndian>(*val).unwrap();
                vec!['R' as u8, buf[0], buf[1], '\n' as u8]
            },
            SerialSenderMessage::GetStatus(serial_status_request) => {
                match *serial_status_request {
                    SerialStatusRequest::BatteryVoltage => {"Sv\n".to_string().into()},
                    SerialStatusRequest::UltrasoneDistance => {"Sd\n".to_string().into()},
                }
            },
            _ => {vec![]},
        }
    }
}

/*
impl ToString for SerialSenderMessage {
    fn to_string(&self) -> String {
        match self {
            SerialSenderMessage::EnableAudio(status) => {
                format!("A{}\n", if *status {1} else {0})
            },
            SerialSenderMessage::ChangeBitFreq(freq) => {
                let mut buf = vec![];
                buf.write_u16::<BigEndian>(*freq).unwrap();
                format!("B{}{}\n", buf[0], buf[1])
            },
            SerialSenderMessage::ChangeAudioCode(code) => {
                let mut buf = vec![];
                buf.write_u32::<BigEndian>(*code).unwrap();
                format!("C{}{}{}{}\n", buf[0], buf[1], buf[2], buf[3])
            },
            SerialSenderMessage::ChangeDirectionPWM(val) => {
                format!("D{}\n", val)
            },
            SerialSenderMessage::ChangeCarrierFreq(freq) => {
                let mut buf = vec![];
                buf.write_u16::<BigEndian>(*freq).unwrap();
                format!("F{}{}\n", buf[0], buf[1])
            },
            SerialSenderMessage::ChangeMotorPWM(val) => {
                format!("M{}\n", val)
            },
            SerialSenderMessage::ChangeRepetitionCounter(val) => {
                let mut buf = vec![];
                buf.write_u16::<BigEndian>(*val).unwrap();
                format!("R{}{}\n", buf[0], buf[1])
            },
            SerialSenderMessage::GetStatus(serial_status_request) => {
                match *serial_status_request {
                    SerialStatusRequest::BatteryVoltage => {"Sv\n".to_string()},
                    SerialStatusRequest::UltrasoneDistance => {"Sd\n".to_string()},
                }
            },
            _ => {"".to_string()},
        }
    }
}
*/