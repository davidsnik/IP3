use iced::futures::channel::mpsc::Sender;
use crate::gui::Mode;
use crate::microphone::MicrophonesData;
use crate::steering::SteeringMessage;
use crate::localisation::localisation_mode::LocalisationMode;

#[derive(Debug, Clone)]
pub enum LocalisationMessage {
    ReceivedSteeringSubscriptionSender(Sender<SteeringMessage>),
    ChangedMode(Mode),
    ChangedLocalisationMode(LocalisationMode),
    ReceivedMicrophoneData(MicrophonesData),
}