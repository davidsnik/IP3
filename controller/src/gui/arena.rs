use std::cmp::min;
use std::f32::consts::PI;

use iced::widget::canvas::path::Builder;
use iced::{mouse, Point};
use iced::widget::canvas::{self, Fill, Frame, LineCap, LineJoin, Path, Stroke};
use iced::{Color, Rectangle, Renderer, Theme};
use iced_futures::core::text::Editor;

use crate::constants::{ARENA_WIDTH, MIC1_POS};
use crate::localisation::location::Location;
use crate::steering::carmodel::CarModelDataFrame;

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
    pub car_model_data_frame: Option<CarModelDataFrame>,
    pub obstacles: Option<Vec<(f64, f64)>>,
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

        let real_coords_to_pixel_coords = |x, y| -> Point {
            Point {x: (x/self.arena_width)*bounds.width, y: bounds.height - (y/self.arena_height)*bounds.height}
        };

        let mut draw_mic = |p: Point, n: u8| {
            let mic = canvas::Path::circle(p, 0.2*ppm);
            frame.fill(&mic, Color::BLACK);

            let mut text = canvas::Text::default();
            text.content = format!("{}", n);
            text.color = Color::from_rgb8(255, 255, 255);
            text.position = p.clone();
            text.position.x -= 0.05*ppm;
            text.position.y -= 0.1*ppm;
            match n {
                1 => {
                    text.position.x += 0.08*ppm;
                    text.position.y -= 0.06*ppm;
                },
                2 => {
                    text.position.x += 0.08*ppm;
                    text.position.y += 0.06*ppm;
                },
                3 => {
                    text.position.x -= 0.08*ppm;
                    text.position.y += 0.06*ppm;
                },
                4 => {
                    text.position.x -= 0.08*ppm;
                    text.position.y -= 0.06*ppm;
                },
                5 => {
                    text.position.x += 0.08*ppm;
                },
                _ => {}
            }
            frame.fill_text(text);
        };
        draw_mic(real_coords_to_pixel_coords(self.mic1_pos.0, self.mic1_pos.1), 1);
        draw_mic(real_coords_to_pixel_coords(self.mic2_pos.0, self.mic2_pos.1), 2);
        draw_mic(real_coords_to_pixel_coords(self.mic3_pos.0, self.mic3_pos.1), 3);
        draw_mic(real_coords_to_pixel_coords(self.mic4_pos.0, self.mic4_pos.1), 4);
        draw_mic(real_coords_to_pixel_coords(self.mic5_pos.0, self.mic5_pos.1), 5);


        match self.mode {
            Mode::Inactive |
            Mode::WallTest |
            Mode::PulseRecording => {},
            Mode::Manual |
            Mode::Localisation |
            Mode::ChallengeA { target_coords: _ } |
            Mode::ChallengeB { target_coords_a: _, target_coords_b: _ } |
            Mode::ChallengeC { target_coords: _ } |
            Mode::ChallengeD { target_coords: _ } |
            Mode::FreeChallenge { target_coords: _ } => {
                let mut draw_ob = |p: Point| {
                    let ob = canvas::Path::circle(p, 0.2*ppm);
                    frame.fill(&ob, Color::from_rgb8(214, 194, 9));
                };
                if let Some(obs) = &self.obstacles {
                    for ob in obs {
                        draw_ob(real_coords_to_pixel_coords(ob.0 as f32, ob.1 as f32));
                    }
                }
            },
        }

        let mut draw_checkpoint = |p: Point, n: u16| {
            let checkpoint = canvas::Path::circle(p, 0.1*ppm);
            frame.fill(&checkpoint, Color::from_rgb8(255, 0, 255));

            let mut text = canvas::Text::default();
            text.content = format!("{}", n);
            text.color = Color::from_rgb8(255, 255, 255);
            text.position = p.clone();
            text.position.x -= 0.05*ppm;
            text.position.y -= 0.1*ppm;
            frame.fill_text(text);
        };
        match &self.mode {
            Mode::Inactive | Mode::Manual | Mode::WallTest | Mode::PulseRecording | Mode::Localisation => {},
            Mode::ChallengeA { target_coords } | Mode::ChallengeC { target_coords } | Mode::ChallengeD { target_coords } => {
                draw_checkpoint(real_coords_to_pixel_coords(target_coords.0 as f32, target_coords.1 as f32), 1);
            },
            Mode::ChallengeB { target_coords_a, target_coords_b } => {
                draw_checkpoint(real_coords_to_pixel_coords(target_coords_a.0 as f32, target_coords_a.1 as f32), 1);
                draw_checkpoint(real_coords_to_pixel_coords(target_coords_b.0 as f32, target_coords_b.1 as f32), 2);
            },
            Mode::FreeChallenge { target_coords } => {
                for (i, coords) in target_coords.iter().enumerate() {
                    draw_checkpoint(real_coords_to_pixel_coords(coords.0 as f32, coords.1 as f32), (i+1) as u16);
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

                    let center = real_coords_to_pixel_coords(pos.0, pos.1);

                    let err_circle = canvas::Path::circle(center, error.powf(0.25)*ppm);
                    frame.fill(&err_circle, Color::from_rgb8(255, 0, 0));

                    let car_circle = canvas::Path::circle(center, 0.1*ppm);
                    frame.fill(&car_circle, Color::from_rgb8(0, 255, 0))        
                }

                const UNIT_SPEED: f64 = 1.5;

                let draw_model_pos = |(x, y): (f64, f64), frame: &mut Frame<_>| {
                    let model_pos = canvas::Path::circle(real_coords_to_pixel_coords(x as f32, y as f32), 0.1*ppm);
                    frame.fill(&model_pos, Color::from_rgb8(0, 0, 255));
                };

                let draw_vector = |tail: Point, head: Point, color: Color, frame: &mut Frame<_>| {
                    let dx = head.x - tail.x;
                    let dy = head.y - tail.y;
                    let veclen = (dx.powi(2) + dy.powi(2)).powf(0.5);
                    let headlen = 0.25 * veclen;
                    let angle = dy.atan2(dx);

                    let stroke = Stroke::default()
                        .with_color(color)
                        .with_line_cap(LineCap::Round)
                        .with_line_join(LineJoin::Round)
                        .with_width(4.0);

                    let v1 = Point {
                        x: head.x - headlen * (angle - (PI / 6.0)).cos(),
                        y: head.y - headlen * (angle - (PI / 6.0)).sin(),
                    };
                    let v2 = Point {
                        x: head.x - headlen * (angle + (PI / 6.0)).cos(),
                        y: head.y - headlen * (angle + (PI / 6.0)).sin(),
                    };

                    let mut path_builder = Builder::new();
                    path_builder.move_to(tail);
                    path_builder.line_to(head);
                    path_builder.line_to(v1);
                    path_builder.move_to(head);
                    path_builder.line_to(v2);
                    let path = path_builder.build();

                    frame.stroke(&path, stroke);
                };

                let draw_model_velocity = |(x, y): (f64, f64), orientation: f64, speed: f64, frame: &mut Frame<_>| {
                    let speed_factor = speed/UNIT_SPEED;

                    let (x_norm, y_norm) = (orientation.cos(), orientation.sin());
                    let (x_scaled, y_scaled) = (speed_factor*x_norm, speed_factor*y_norm);

                    let vector_tail_pos = real_coords_to_pixel_coords(x as f32, y as f32);

                    let vector_head_pos_norm = real_coords_to_pixel_coords((x_norm + x) as f32, (y_norm + y) as f32);
                    let vector_head_pos_scaled = real_coords_to_pixel_coords((x_scaled + x) as f32, (y_scaled + y) as f32);
                    
                    draw_vector(vector_tail_pos, vector_head_pos_norm, Color::from_rgb8(255, 0, 0), frame);
                    draw_vector(vector_tail_pos, vector_head_pos_scaled, Color::from_rgb8(0, 255, 0), frame);
                };

                (|| {if let Some(model_data_frame) = &self.car_model_data_frame {
                    if model_data_frame.position.is_none() {
                        return;
                    }
                    let position = model_data_frame.position.unwrap();

                    draw_model_pos(position, &mut frame);
                    
                    if model_data_frame.orientation.is_none() {
                        return;
                    }
                    let orientation = model_data_frame.orientation.unwrap();

                    let speed = if model_data_frame.speed.is_none() {
                        UNIT_SPEED
                    } else {
                        model_data_frame.speed.unwrap()
                    };

                    draw_model_velocity(position, orientation, speed, &mut frame);
                }})();
            }
        }

        vec![frame.into_geometry()]
    }
}

impl Arena {
    pub fn set_mode(&mut self, mode: Mode) {
        if let Mode::Inactive = &mode {
            self.localiser_location = None;
            self.car_model_data_frame = None;
            self.obstacles = None;
        }
        self.mode = mode;
    }
}