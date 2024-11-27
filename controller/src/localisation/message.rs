use iced::futures::channel::mpsc::Sender;
use crate::gui::Mode;
use crate::signals_processing::microphone::MicrophonesData;
use crate::steering::SteeringMessage;


#[derive(Debug, Clone)]
pub enum LocalisationMessage {
    ReceivedSteeringSubscriptionSender(Sender<SteeringMessage>),
    ChangedMode(Mode),

    ReceivedMicrophoneData(MicrophonesData),
}