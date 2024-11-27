use iced::futures::channel::mpsc::Sender;
use crate::localisation::location::Location;
use crate::serial::SerialSenderMessage;



#[derive(Debug, Clone)]
pub enum SteeringMessage {
    ReceivedSerialSubscriptionSender(Sender<SerialSenderMessage>),
    ReceivedNewLocation(Location),
    UltrasoneDataLeft(u16),
    UltrasoneDataRight(u16),
    VoltageData(f32)
}