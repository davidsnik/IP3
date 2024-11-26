use iced::futures::channel::mpsc::Sender;

use crate::steering::SteeringMessage;


#[derive(Debug, Clone)]
pub enum ObstacleMessage {
    ReceivedSteeringSubscriptionSender(Sender<SteeringMessage>),

    UltrasoneData(u16, u16),
    VoltageData(f32)
}