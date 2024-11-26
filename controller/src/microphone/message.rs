use iced::futures::channel::mpsc::Sender;

use crate::{localisation::LocalisationMessage, serial::SerialSenderMessage};



#[derive(Debug, Clone)]
pub enum MicrophoneMessage {
    ReceivedLocalisationSubscriptionSender(Sender<LocalisationMessage>),
    ReceivedSerialSubscriptionSender(Sender<SerialSenderMessage>),

}