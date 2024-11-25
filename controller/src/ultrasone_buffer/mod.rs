const BUFFER_SIZE: u64 = 5;

pub struct UltraSoneBuffer {
    pub left_messages: Vec<SerialPortReceiverMessage>,
    pub right_messages: Vec<SerialPortReceiverMessage>
}

impl UltraSoneBuffer {
    pub fn new() -> Self {
        Self {
            left_messages: vec![],
            right_messages: vec![],
        }
    }

    pub fn handle_new_message(&mut self, new_message: SerialPortReceiverMessage) {
        
        match SerialPortReceiverMessage {
            SerialPortReceiverMessage::


        }
        
        self.left_messages.insert(0, new_message);
        if self.left_messages.len() > BUFFER_SIZE {
            self.left_messages.pop();
        }
        
        




    }


}