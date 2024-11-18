use std::str::FromStr;
use std::string::ToString;

pub enum SerialPortReceiverMessage {

}

#[derive(Debug, PartialEq, Eq)]
pub struct ParseSerialPortReceiverMessageError;

impl FromStr for SerialPortReceiverMessage {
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


pub enum SerialPortSenderMessage {

}

impl ToString for SerialPortSenderMessage {
    fn to_string(&self) -> String {
        match self {
            _ => String::from_str("").unwrap()
        }
    }
}