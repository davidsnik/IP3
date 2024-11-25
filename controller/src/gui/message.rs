use iced::futures::channel::mpsc::Sender;

use crate::serial::{SerialPortReceiverMessage, SerialPortSenderMessage};




#[derive(Debug, Clone)]
pub enum IcedMessage {
    SerialServiceStarted(Sender<SerialPortSenderMessage>),
    SerialServiceMessage(SerialPortReceiverMessage),
    IcedEventOccured(iced::Event),
    Exit
}