use iced::futures::channel::mpsc::Sender;

use crate::{localisation::{location::Location, LocalisationMessage}, microphone::MicrophoneMessage, serial::{SerialReceiverMessage, SerialSenderMessage}, steering::{carmodel::CarModelDataFrame, SteeringMessage}};
use crate::localisation::localisation_mode::LocalisationMode;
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
    RemovePopup,
    
    ChoseLocalisationMode(LocalisationMode),

    UpdatedLocaliserLocation(Location),
    UpdatedCarModelDataFrame(CarModelDataFrame),
    UpdatedObstacles(Vec<(f64, f64)>),

    IcedEventOccured(iced::Event),

    Exit
}