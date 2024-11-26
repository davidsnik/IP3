use std::cmp::min;

use iced::{mouse, Point};
use iced::widget::canvas::{self, Fill};
use iced::{Color, Rectangle, Renderer, Theme};

use crate::constants::{ARENA_WIDTH, MIC1_POS};

    
#[derive(Debug, Default)]
pub struct Arena {
    pub arena_width: f32,
    pub arena_height: f32,
    pub car_width: f32,
    pub car_length: f32,
    pub mic1_pos: (f32, f32, f32),
    pub mic2_pos: (f32, f32, f32),
    pub mic3_pos: (f32, f32, f32),
    pub mic4_pos: (f32, f32, f32),
    pub mic5_pos: (f32, f32, f32),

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
        frame.fill_rectangle(Point {x: 0.0, y: 0.0}, bounds.size(), Color::WHITE);

        let mut draw_mic = |p: Point, n: u8| {
            let mic = canvas::Path::circle(p, (if bounds.width < bounds.height {bounds.width} else {bounds.height})/25.0);
            frame.fill(&mic, Color::BLACK);
        };
        draw_mic(Point {x: (self.mic1_pos.0/self.arena_width)*bounds.width, y: (self.mic1_pos.1/self.arena_height)*bounds.height}, 1);
        draw_mic(Point {x: (self.mic2_pos.0/self.arena_width)*bounds.width, y: (self.mic2_pos.1/self.arena_height)*bounds.height}, 2);
        draw_mic(Point {x: (self.mic3_pos.0/self.arena_width)*bounds.width, y: (self.mic3_pos.1/self.arena_height)*bounds.height}, 3);
        draw_mic(Point {x: (self.mic4_pos.0/self.arena_width)*bounds.width, y: (self.mic4_pos.1/self.arena_height)*bounds.height}, 4);
        draw_mic(Point {x: (self.mic5_pos.0/self.arena_width)*bounds.width, y: (self.mic5_pos.1/self.arena_height)*bounds.height}, 5);

        
        println!("{:?}", bounds);

        vec![frame.into_geometry()]
    }
}