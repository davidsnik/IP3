use iced::widget::{button, column, text, Column};

#[derive(Debug, Default)]
pub struct IcedState {
    pub value: i32,
}

#[derive(Debug, Clone)]
pub enum IcedMessage {
    Increment,
    Decrement,
    CtrlC,
    TestConcurrent,
}

impl IcedState {
    pub fn view(&self) -> Column<IcedMessage> {
        // We use a column: a simple vertical layout
        column![
            // The increment button. We tell it to produce an
            // `Increment` message when pressed
            button("+").on_press(IcedMessage::Increment),

            // We show the value of the counter here
            text(self.value).size(50),

            // The decrement button. We tell it to produce a
            // `Decrement` message when pressed
            button("-").on_press(IcedMessage::Decrement),
        ]
    }

    pub fn update(&mut self, message: IcedMessage) {
        match message {
            IcedMessage::Increment => {
                self.value += 1;
            }
            IcedMessage::Decrement => {
                self.value -= 1;
            }
            IcedMessage::CtrlC => {
                // TODO
            }
            IcedMessage::TestConcurrent => {
                self.value += 1
            }
        }
    }
}

