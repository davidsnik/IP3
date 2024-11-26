use iced::futures::channel::mpsc::Sender;

use crate::steering::SteeringMessage;


#[derive(Debug, Clone)]
pub enum LocalisationMessage {
    ReceivedSteeringSubscriptionSender(Sender<SteeringMessage>),

    
}