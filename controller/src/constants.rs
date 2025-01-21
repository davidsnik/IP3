use std::{env, fs::create_dir, path::{Path, PathBuf}};
use iced::widget::canvas::path::lyon_path::geom::euclid::num::Ceil;
use lazy_static::lazy_static;

pub const SUBSCRIPTION_STREAM_CHANNEL_SIZE: usize = 10;
pub const INTER_SUBSCRIPTION_CHANNEL_SIZE: usize = 10;
pub const SERIAL_MANAGER_CHANNEL_SIZE: usize = 10;
pub const PA_STREAM_CHANNEL_SIZE: usize = 10;

pub const ARENA_WIDTH: f64 = 4.595; // meters
pub const ARENA_HEIGHT: f64 = 4.61; // meters

pub const CAR_WIDTH: f64 = 0.417;
pub const CAR_LENGTH: f64 = 0.518;
pub const CAR_HEIGHT: f64 = 0.248;
pub const CAR_DIST_BEACON_TO_FRONT: f64 = 0.155;
pub const CAR_DIST_FRONT_TO_ULTRASONE_DIST: f64 = 0.17;

pub const MIC1_POS: (f64, f64, f64) = (0.0, 0.0, 0.5);
pub const MIC2_POS: (f64, f64, f64) = (0.0, 4.61, 0.5);
pub const MIC3_POS: (f64, f64, f64) = (4.595, 4.61, 0.5);
pub const MIC4_POS: (f64, f64, f64) = (4.595, 0.0, 0.5);
pub const MIC5_POS: (f64, f64, f64) = (-0.03, 2.315, 0.80);

pub const ULTRASONE_REQUEST_INTERVAL: u64 = 100; // ms
pub const VOLTAGE_REQUEST_INTERVAL: u64 = 1000; // ms
pub const SERIAL_REQUEST_MIN_INTERVAL: u64 = 80; // ms
pub const SERIAL_RECV_INTERVAL: u64 = 50; // ms

pub const SPEED_OF_SOUND_THROUGH_AIR: f64 = 343.0; // m/s
pub const LOCALISER_MAXIMUM_ERROR: f64 = 1.0;

pub const SERIAL_PORT_PATH: &str = "/dev/rfcomm0";
pub const SERIAL_BAUDRATE: u32 = 115200;

pub const MANUAL_DRIVING_FORWARD_PWM: u8 = 165;
pub const MANUAL_DRIVING_BACKWARD_PWM: u8 = 135;
pub const MANUAL_DRIVING_LEFT_PWM: u8 = 200;
pub const MANUAL_DRIVING_RIGHT_PWM: u8 = 100;

pub const BEACON_BIT_FREQ: u16 = 2000;
pub const BEACON_AUDIO_CODE: u32 = 0xe4a45197;
pub const BEACON_CARRIER_FREQ: u16 = 5500;
// repetition counter acts like freq. Double length repetition counter seems to double period
// 25000 = 5sec => 5/25000 = 0.0002 sec/repcount
pub const BEACON_REPETITION_COUNTER: u16 = 750;

pub const MICROPHONE_DEVICE_NAME_PREFIX: &str = "AudioBox 1818 VSL: USB Audio";
pub const MICROPHONE_CHANNEL_COUNT: i32 = 5;
pub const MICROPHONE_SAMPLE_FREQ: f64 = 44100.0; // Hz
pub const MICROPHONE_BUFFER_PERIOD: f64 = 0.01; // s
pub const MICROPHONE_PULSE_SEQUENCE_DURATION: f64 = 0.16; // s
pub const MICROPHONE_PULSE_COOLDOWN_DURATION: f64 = 0.1; // s
pub const MICROPHONE_SIGNAL_PULSE_ABS_MAX_THRESHOLD: f64 = 500.0;
pub const MICROPHONE_FRAMES_PER_CHANNEL_BUFFER: u32 = (MICROPHONE_SAMPLE_FREQ*(MICROPHONE_BUFFER_PERIOD)) as u32;
pub const MICROPHONE_CHANNEL_BUFFERS_PER_PULSE_SEQUENCE: f64 = MICROPHONE_PULSE_SEQUENCE_DURATION/MICROPHONE_BUFFER_PERIOD;
pub const MICROPHONE_CHANNEL_BUFFERS_PER_PULSE_COOLDOWN: f64 = MICROPHONE_PULSE_COOLDOWN_DURATION/MICROPHONE_BUFFER_PERIOD;
pub const MICROPHONE_ENABLE_FILTERING: bool = false;
pub const MICROPHONE_FILTER_FREQ_CENTER: f64 = BEACON_CARRIER_FREQ as f64;
pub const MICROPHONE_FILTER_FREQ_WIDTH: f64 = 5000.0;
pub const MICROPHONE_RECORDING_PADDING_ZEROS: usize = 100;

pub const STEERING_WALL_TEST_MIN_SENSOR_VAL: u16 = 180;
pub const STEERING_WALL_TEST_SPEED_FORWARD: u8 = 165;
pub const STEERING_WALL_TEST_BRAKE_DURATION: u64 = 500; // ms
pub const STEERING_WALL_TEST_AFTER_BREAK_DURATION: u64 = 2000; // ms
pub const STEERING_CAR_MODEL_BUFFER_LEN: usize = 10;
pub const STEERING_OBSTACLE_DETECTOR_INTERVAL: u64 = 500; // ms
pub const STEERING_CAR_MODEL_INTERVAL: u64 = 25; // ms
pub const STEERING_CAR_STEERING_INTERVAL: u64 = 50; // ms
pub const STEERING_CAR_MIN_DIST_FROM_OBS: f64 = 40e-2; // m
pub const STEERING_CAR_PAUSE_TIME: u128 = 10000; // ms

pub const ACCEL_CONSTANT_A: f64 = 0.2;
pub const ACCEL_CONSTANT_B: f64 = 0.00000001;
pub const LENGTH_BETWEEN_AXIS: f64 = 0.34;
pub const ERROR_CONSTANT_A: f64 = 0.01;
pub const ERROR_CONSTANT_B: f64 = 0.001;
pub const CAR_SPEED_TO_M_PER_SECOND_RATIO: f64 = 0.14;
pub const AGRESSIVE: f64 = 1.0;
pub const BREAKING: f64 = 0.02;
pub const STARTING_VOLTAGE: f64 = 18.1;
pub const STEERING_ANGLE_THRESHOLD: f64 = 0.04;
pub const CAR_MODEL_MIN_LOCALISATION_DIST: f64 = 0.2;
pub const CAR_MODEL_MAX_STEERING_ANGLE: f64 = 0.41;

pub const MINIMUM_FREQUENCY: f64 = -70.0;
pub const MAXIMUM_FREQUENCY: f64 = 70.0;
pub const FREQUENCY_DENSITY: usize = 21;

pub const OBSTACLE_DETECTOR_MIN_DIST_BETWEEN_OBS: f64 = 0.025; // m
pub const OBSTACLE_DETECTOR_MAX_ULTRASONE_DISTANCE: u16 = 80; // cm
pub const OBSTACLE_DETECTOR_MIN_ULTRASONE_DISTANCE: u16 = 40; // cm
pub const OBSTACLE_DETECTOR_ULTRASONE_BEAM_ANGLE: f64 = 0.426733; // rad

lazy_static! {
    pub static ref OUTPUT_DIR: PathBuf = {
        let mut dir = env::current_dir().unwrap();
        dir.push(Path::new("out"));
        if !dir.is_dir() {
            create_dir(&dir).unwrap();
        }
        dir
    };
    pub static ref WALL_TEST_OUTPUT_DIR: PathBuf = {
        let mut dir = OUTPUT_DIR.clone();
        dir.push(Path::new("wall_test"));
        if !dir.is_dir() {
            create_dir(&dir).unwrap();
        }
        dir
    };
    pub static ref MIC_RECORDING_OUTPUT_DIR: PathBuf = {
        let mut dir = OUTPUT_DIR.clone();
        dir.push(Path::new("mic_recordings"));
        if !dir.is_dir() {
            create_dir(&dir).unwrap();
        }
        dir
    };
    pub static ref MIC_RECORDING_PULSELESS_OUTPUT_DIR: PathBuf = {
        let mut dir = MIC_RECORDING_OUTPUT_DIR.clone();
        dir.push(Path::new("pulseless"));
        if !dir.is_dir() {
            create_dir(&dir).unwrap();
        }
        dir
    };
    pub static ref MIC_RECORDING_PULSED_OUTPUT_DIR: PathBuf = {
        let mut dir = MIC_RECORDING_OUTPUT_DIR.clone();
        dir.push(Path::new("pulsed"));
        if !dir.is_dir() {
            create_dir(&dir).unwrap();
        }
        dir
    };
}
