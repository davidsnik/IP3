mod gui;
mod subscriptions;
mod serial;
mod constants;

use std::time::Duration;

use gui::IcedState;
use serial::SerialPortManager;
use serial::SerialPortReceiverMessage;
use serial::SerialPortSenderMessage;
use serial::SerialStatusRequest;
use serialport::SerialPortType;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let ports = serialport::available_ports().unwrap();
    for port in ports {
        if let SerialPortType::BluetoothPort = port.port_type {
            println!("{}", port.port_name);
        } else {
            println!("{} {:?}", port.port_name, port.port_type);
        }
    }


    let mut serial_manager = SerialPortManager::new("/dev/rfcomm0".to_string(), 9600);
    serial_manager.start().await;
    sleep(Duration::from_secs(2)).await;
    serial_manager.send(SerialPortSenderMessage::ChangeMotorPWM(200)).await.unwrap();
    sleep(Duration::from_secs(2)).await;
    serial_manager.send(SerialPortSenderMessage::GetStatus(SerialStatusRequest::All)).await.unwrap();
    sleep(Duration::from_secs(10)).await;
    let SerialPortReceiverMessage::TEMPORARY(msg) = serial_manager.recv().await.unwrap();
    println!("{}", msg);
    

    /*iced::application("KITT Controller", IcedState::update, IcedState::view)
    .subscription(IcedState::subscription)
    .exit_on_close_request(true)
    .run_with(move || {
        (IcedState::new(constants::ARENA_WIDTH, constants::ARENA_HEIGHT), iced::Task::none())
    })
    .unwrap();*/
}
