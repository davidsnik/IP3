mod manager;
mod message;

pub use manager::SerialPortManager;
pub use message::{SerialPortSenderMessage, SerialPortReceiverMessage, SerialStatusRequest};