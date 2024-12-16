use std::cmp::min;

use iced::{mouse, Point};
use iced::widget::canvas::{self, Fill};
use iced::{Color, Rectangle, Renderer, Theme};

use crate::constants::{ARENA_WIDTH, MIC1_POS};
use crate::localisation::location::Location;

use super::Mode;

    
#[derive(Debug, Default)]
pub struct Arena {
    pub mode: Mode,

    pub arena_width: f32,
    pub arena_height: f32,
    pub car_width: f32,
    pub car_length: f32,
    pub mic1_pos: (f32, f32, f32),
    pub mic2_pos: (f32, f32, f32),
    pub mic3_pos: (f32, f32, f32),
    pub mic4_pos: (f32, f32, f32),
    pub mic5_pos: (f32, f32, f32),

    pub localiser_location: Option<Location>, // meters
    pub orientation: Option<(f32, f32)>, // unit vector
    pub velocity: Option<(f32, f32)>, // meters per second
    pub acceleration: Option<(f32, f32)>, // meters per second^2
    pub obstacles: Vec<(f32, f32)>, // meters]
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

        let ppm = if bounds.width < bounds.height {bounds.width/self.arena_width} else {bounds.height/self.arena_height}; // pixels per meter

        let mut draw_mic = |p: Point, n: u8| {
            let mic = canvas::Path::circle(p, 0.2*ppm);
            frame.fill(&mic, Color::BLACK);
        };
        draw_mic(Point {x: (self.mic1_pos.0/self.arena_width)*bounds.width, y: (self.mic1_pos.1/self.arena_height)*bounds.height}, 1);
        draw_mic(Point {x: (self.mic2_pos.0/self.arena_width)*bounds.width, y: (self.mic2_pos.1/self.arena_height)*bounds.height}, 2);
        draw_mic(Point {x: (self.mic3_pos.0/self.arena_width)*bounds.width, y: (self.mic3_pos.1/self.arena_height)*bounds.height}, 3);
        draw_mic(Point {x: (self.mic4_pos.0/self.arena_width)*bounds.width, y: (self.mic4_pos.1/self.arena_height)*bounds.height}, 4);
        draw_mic(Point {x: (self.mic5_pos.0/self.arena_width)*bounds.width, y: (self.mic5_pos.1/self.arena_height)*bounds.height}, 5);


        let mut draw_checkpoint = |p: Point, n: u16| {
            let checkpoint = canvas::Path::circle(p, 0.1*ppm);
            frame.fill(&checkpoint, Color::from_rgb8(255, 0, 255));
        };
        match &self.mode {
            Mode::Inactive | Mode::Manual | Mode::WallTest | Mode::PulseRecording | Mode::Localisation => {},
            Mode::ChallengeA { target_coords } | Mode::ChallengeC { target_coords } | Mode::ChallengeD { target_coords } => {
                draw_checkpoint(Point {x: target_coords.0 as f32, y: target_coords.1 as f32}, 1);
            },
            Mode::ChallengeB { target_coords_a, target_coords_b } => {
                draw_checkpoint(Point {x: target_coords_a.0 as f32, y: target_coords_a.1 as f32}, 1);
                draw_checkpoint(Point {x: target_coords_b.0 as f32, y: target_coords_b.1 as f32}, 1);
            },
            Mode::FreeChallenge { target_coords } => {
                for (i, coords) in target_coords.iter().enumerate() {
                    draw_checkpoint(Point {x: coords.0 as f32, y: coords.1 as f32}, (i+1) as u16);
                }
            }
        }

        match self.mode {
            Mode::Inactive | Mode::Manual | Mode::WallTest | Mode::PulseRecording => {},
            Mode::Localisation | Mode::ChallengeA { target_coords: (_, _) } | Mode::ChallengeB { target_coords_a: _, target_coords_b: _ } 
            | Mode::ChallengeC { target_coords: _ } | Mode::ChallengeD { target_coords: _ } | Mode::FreeChallenge { target_coords: _ } => {
                if let Some(loc) = &self.localiser_location {
                    let pos = (loc.position.0 as f32, loc.position.1 as f32);
                    let error = loc.error as f32;

                    let center = Point { x: (pos.0/self.arena_width)*bounds.width, y: bounds.height - (pos.1/self.arena_height)*bounds.height };

                    let err_circle = canvas::Path::circle(center, error.powf(0.25)*ppm);
                    frame.fill(&err_circle, Color::from_rgb8(255, 0, 0));

                    let car_circle = canvas::Path::circle(center, 0.1*ppm);
                    frame.fill(&car_circle, Color::from_rgb8(0, 255, 0))        
                }
            }
        }

        vec![frame.into_geometry()]
    }
}

impl Arena {
    pub fn set_mode(&mut self, mode: Mode) {
        if let Mode::Inactive = &mode {
            self.localiser_location = None;
            self.orientation = None;
            self.velocity = None;
            self.acceleration = None;
            self.obstacles.truncate(0);
        }
        self.mode = mode;
    }
}