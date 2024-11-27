use iced::futures::channel::mpsc::Sender;

use crate::{gui::Mode, localisation::LocalisationMessage, serial::SerialSenderMessage};



#[derive(Debug, Clone)]
pub enum MicrophoneMessage {
    ReceivedLocalisationSubscriptionSender(Sender<LocalisationMessage>),
    ChangedMode(Mode)
}