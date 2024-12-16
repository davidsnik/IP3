use iced::futures::channel::mpsc::Sender;

use crate::{localisation::{location::Location, LocalisationMessage}, microphone::MicrophoneMessage, serial::{SerialReceiverMessage, SerialSenderMessage}, steering::SteeringMessage};

use super::Mode;




#[derive(Debug, Clone)]
pub enum IcedMessage {
    SerialServiceStarted(Sender<SerialSenderMessage>),
    MicrophoneServiceStarted(Sender<MicrophoneMessage>),
    LocalisationServiceStarted(Sender<LocalisationMessage>),
    SteeringServiceStarted(Sender<SteeringMessage>),

    ContentUpdateFieldChallengeA(String),
    ContentUpdateFieldChallengeB(String),
    ContentUpdateFieldChallengeC(String),
    ContentUpdateFieldChallengeD(String),
    ContentUpdateFieldFreeChallenge(String),

    ChangedMode(Mode),
    ChallengeDone,

    UpdatedLocaliserLocation(Location),

    IcedEventOccured(iced::Event),

    Exit
}