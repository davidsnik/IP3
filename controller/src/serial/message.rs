use std::str::FromStr;
use std::string::ToString;

use byteorder::{BigEndian, WriteBytesExt};

#[derive(Debug, Clone)]
pub enum SerialPortReceiverMessage {
    UltrasoneData(u16, u16),
    VoltageData(f32)
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParseSerialPortReceiverMessageError;

impl FromStr for SerialPortReceiverMessage { // TODO
    type Err = ParseSerialPortReceiverMessageError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() == 0 {
            return Err(ParseSerialPortReceiverMessageError);
        }

        match s {
            _ => Err(ParseSerialPortReceiverMessageError)
        }
    }
}


pub enum SerialStatusRequest {
    BatteryVoltage,
    UltrasoneDistance,
}

pub enum SerialPortSenderMessage { // See KITT datasheet for more details
    EnableAudio(bool), // true (1) enabled. false (0) disabled.
    ChangeBitFreq(u16), // Default value: 5000 Hz
    ChangeAudioCode(u32), // Default value: 0
    ChangeDirectionPWM(u8), // Default value 150
    ChangeCarrierFreq(u16), // Default value: 15000 Hz
    ChangeMotorPWM(u8), // Default value: 150
    ChangeRepetitionCounter(u16), // Default value: 25000 Hz
    GetStatus(SerialStatusRequest),

}

impl ToString for SerialPortSenderMessage {
    fn to_string(&self) -> String {
        match self {
            SerialPortSenderMessage::EnableAudio(status) => {
                format!("A{}\n", if *status {1} else {0})
            },
            SerialPortSenderMessage::ChangeBitFreq(freq) => {
                let mut buf = vec![];
                buf.write_u16::<BigEndian>(*freq).unwrap();
                format!("B{}{}\n", buf[0], buf[1])
            },
            SerialPortSenderMessage::ChangeAudioCode(code) => {
                let mut buf = vec![];
                buf.write_u32::<BigEndian>(*code).unwrap();
                format!("C{}{}{}{}\n", buf[0], buf[1], buf[2], buf[3])
            },
            SerialPortSenderMessage::ChangeDirectionPWM(val) => {
                format!("D{}\n", val)
            },
            SerialPortSenderMessage::ChangeCarrierFreq(freq) => {
                let mut buf = vec![];
                buf.write_u16::<BigEndian>(*freq).unwrap();
                format!("F{}{}\n", buf[0], buf[1])
            },
            SerialPortSenderMessage::ChangeMotorPWM(val) => {
                format!("M{}\n", val)
            },
            SerialPortSenderMessage::ChangeRepetitionCounter(val) => {
                let mut buf = vec![];
                buf.write_u16::<BigEndian>(*val).unwrap();
                format!("R{}{}\n", buf[0], buf[1])
            },
            SerialPortSenderMessage::GetStatus(serial_status_request) => {
                match *serial_status_request {
                    SerialStatusRequest::BatteryVoltage => {"Sv\n".to_string()},
                    SerialStatusRequest::UltrasoneDistance => {"Sd\n".to_string()},
                }
            },
        }
    }
}