
pub struct UltraSoneBuffer {
    pub left_messages: Vec<SerialPortReceiverMessage>,
    pub right_messages: Vec<SerialPortReceiverMessage>,
}

impl UltraSoneBuffer {
    pub fn new() -> Self {
        Self {
            left_messages: vec![],
            right_messages: vec![],
        }
    }

    pub fn handle_new_message(&mut self, new_message: SerialPortReceiverMessage) {   
        match new_message{
            new_message::UltrasoneData(leftultra, rightultra) => {
                self.left_messages.insert(0, leftultra);
                if self.left_messages.len() > BUFFER_SIZE {
                self.left_messages.pop();
                }
                
                self.right_messages.insert(0, rightultra);
                if self.right_messages.len() > BUFFER_SIZE {
                self.right_messages.pop();
                }
            }
        }
        
        left_messages.sort();
        right_messages.sort();

        let mut left_median = 0.0;
        let mut right_median = 0.0;

        if BUFFER_SIZE % 2 == 0 {
            left_median = Some((left_messages[BUFFER_SIZE / 2 - 1] as f64 + left_messages[BUFFER_SIZE / 2 - 1] as f64) / 2.0);
            right_median = Some((right_messages[BUFFER_SIZE / 2 - 1] as f64 + right_messages[BUFFER_SIZE / 2 - 1] as f64) / 2.0);
        } else {
            left_median = Some(left_messages[BUFFER_SIZE / 2] as f64);
            right_median = Some(right_messages[BUFFER_SIZE / 2] as f64);
        }
        

        
        




    }


}