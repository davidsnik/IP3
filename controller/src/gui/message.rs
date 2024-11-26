use iced::futures::channel::mpsc::Sender;

use crate::{localisation::LocalisationMessage, microphone::MicrophoneMessage, obstacle::ObstacleMessage, serial::{SerialReceiverMessage, SerialSenderMessage}, steering::SteeringMessage};




#[derive(Debug, Clone)]
pub enum IcedMessage {
    SerialServiceStarted(Sender<SerialSenderMessage>),
    ObstacleServiceStarted(Sender<ObstacleMessage>),
    MicrophoneServiceStarted(Sender<MicrophoneMessage>),
    LocalisationServiceStarted(Sender<LocalisationMessage>),
    SteeringServiceStarted(Sender<SteeringMessage>),

    IcedEventOccured(iced::Event),
    Exit
}