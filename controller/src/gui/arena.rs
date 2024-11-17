use iced::mouse;
use iced::widget::canvas;
use iced::{Color, Rectangle, Renderer, Theme};

    
#[derive(Debug, Default)]
pub struct Arena {
    pub arena_width: f64, // meters
    pub arena_height: f64, // meters
    pub position: Option<(f64, f64)>, // meters
    pub orientation: Option<(f64, f64)>, // unit vector
    pub velocity: Option<(f64, f64)>, // meters per second
    pub acceleration: Option<(f64, f64)>, // meters per second^2
    pub obstacles: Vec<(f64, f64)>, // meters]
}

impl<Message> canvas::Program<Message> for Arena {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        let circle = canvas::Path::circle(frame.center(), 50.0);

        frame.fill(&circle, Color::BLACK);

        vec![frame.into_geometry()]
    }
}