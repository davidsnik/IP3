use std::{env, fs::create_dir, path::{Path, PathBuf}};
use lazy_static::lazy_static;

pub const SUBSCRIPTION_STREAM_CHANNEL_SIZE: usize = 10;
pub const INTER_SUBSCRIPTION_CHANNEL_SIZE: usize = 10;
pub const SERIAL_MANAGER_CHANNEL_SIZE: usize = 10;
pub const PA_STREAM_CHANNEL_SIZE: usize = 10;

pub const ARENA_WIDTH: f64 = 4.6; // meters
pub const ARENA_HEIGHT: f64 = 4.6; // meters

pub const CAR_WIDTH: f64 = 0.417;
pub const CAR_LENGTH: f64 = 0.518;
pub const CAR_HEIGHT: f64 = 0.248;

pub const MIC1_POS: (f64, f64, f64) = (0.0, 0.0, 0.5);
pub const MIC2_POS: (f64, f64, f64) = (0.0, 4.6, 0.5);
pub const MIC3_POS: (f64, f64, f64) = (4.6, 4.6, 0.5);
pub const MIC4_POS: (f64, f64, f64) = (4.6, 0.0, 0.5);
pub const MIC5_POS: (f64, f64, f64) = (0.0, 2.3, 0.8);

pub const ULTRASONE_REQUEST_INTERVAL: u64 = 100; // ms
pub const VOLTAGE_REQUEST_INTERVAL: u64 = 1000; // ms
pub const SERIAL_REQUEST_MIN_INTERVAL: u64 = 80; // ms
pub const SERIAL_RECV_INTERVAL: u64 = 50; // ms

pub const SPEED_OF_SOUND_THROUGH_AIR: f64 = 343.0; // m/s
pub const LOCALISER_PADDING_ZEROS: usize = 20000;
pub const LOCALISER_MAXIMUM_ERROR: f64 = 1.0;

pub const SERIAL_PORT_PATH: &str = "/dev/rfcomm0";
pub const SERIAL_BAUDRATE: u32 = 115200;

pub const MANUAL_DRIVING_FORWARD_PWM: u8 = 165;
pub const MANUAL_DRIVING_BACKWARD_PWM: u8 = 135;
pub const MANUAL_DRIVING_LEFT_PWM: u8 = 200;
pub const MANUAL_DRIVING_RIGHT_PWM: u8 = 100;

pub const BEACON_BIT_FREQ: u16 = 2000;
pub const BEACON_AUDIO_CODE: u32 = 0b0001101101010111011101000101010111;
pub const BEACON_CARRIER_FREQ: u16 = 7500;
// repetition counter acts like freq. Double length repetition counter seems to double period
// 25000 = 5sec => 5/25000 = 0.0002 sec/repcount
pub const BEACON_REPETITION_COUNTER: u16 = 1000;

pub const MICROPHONE_DEVICE_NAME_PREFIX: &str = "AudioBox 1818 VSL: USB Audio";
pub const MICROPHONE_CHANNEL_COUNT: i32 = 5;
pub const MICROPHONE_SAMPLE_FREQ: f64 = 44100.0; // Hz
pub const MICROPHONE_BUFFER_PERIOD: f64 = 3.0*(32.0/(BEACON_BIT_FREQ as f64)); // s
pub const MICROPHONE_FRAMES_PER_CHANNEL_BUFFER: u32 = (MICROPHONE_SAMPLE_FREQ*(MICROPHONE_BUFFER_PERIOD)) as u32;
pub const MICROPHONE_FILTER_FREQ_CENTER: f64 = BEACON_CARRIER_FREQ as f64;
pub const MICROPHONE_FILTER_FREQ_WIDTH: f64 = 100.0;
pub const MICROPHONE_MIN_FILTERED_CHANNEL_PEAK: f64 = 20.0;

pub const STEERING_WALL_TEST_MIN_SENSOR_VAL: u16 = 175;
pub const STEERING_WALL_TEST_SPEED_FORWARD: u8 = 165;
pub const STEERING_WALL_TEST_BRAKE_DURATION: u64 = 500; // ms
pub const STEERING_ULTRASONE_BUFFER_SIZE : u8 = 5;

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