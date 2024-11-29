pub const SUBSCRIPTION_STREAM_CHANNEL_SIZE: usize = 10;
pub const INTER_SUBSCRIPTION_CHANNEL_SIZE: usize = 10;
pub const SERIAL_MANAGER_CHANNEL_SIZE: usize = 10;
pub const PA_STREAM_CHANNEL_SIZE: usize = 10;

pub const ARENA_WIDTH: f64 = 4.6; // meters
pub const ARENA_HEIGHT: f64 = 4.6; // meters

pub const CAR_WIDTH: f64 = 0.417;
pub const CAR_LENGTH: f64 = 0.518;
pub const CAR_HEIGHT: f64 = 0.250;

pub const MIC1_POS: (f64, f64, f64) = (0.0, 0.0, 0.5);
pub const MIC2_POS: (f64, f64, f64) = (0.0, 4.6, 0.5);
pub const MIC3_POS: (f64, f64, f64) = (4.6, 4.6, 0.5);
pub const MIC4_POS: (f64, f64, f64) = (4.6, 0.0, 0.5);
pub const MIC5_POS: (f64, f64, f64) = (0.0, 2.3, 0.8);

pub const ULTRASONE_REQUEST_INTERVAL: u64 = 500; // ms
pub const VOLTAGE_REQUEST_INTERVAL: u64 = 500; // ms
pub const SERIAL_RECV_INTERVAL: u64 = 100;

pub const SPEED_OF_SOUND_THROUGH_AIR: f64 = 343.0; // m/s
pub const LOCALISER_PADDING_ZEROS: usize = 20000;

pub const SERIAL_PORT_PATH: &str = "/dev/rfcomm0";
pub const SERIAL_BAUDRATE: u32 = 115200;

pub const MICROPHONE_DEVICE_INDEX: u32 = 1; // TODO maybe make it so that this is determined automatically (in subscriber)
pub const MICROPHONE_CHANNEL_COUNT: i32 = 5;
pub const MICROPHONE_SAMPLE_FREQ: f64 = 44100.0; // Hz (should be same as reference audio?)
pub const MICROPHONE_BUFFER_PERIOD: f64 = 100.0; // ms
pub const MICROPHONE_FRAMES_PER_BUFFER: u32 = (MICROPHONE_SAMPLE_FREQ*(MICROPHONE_BUFFER_PERIOD*10e-3)*(MICROPHONE_CHANNEL_COUNT as f64)) as u32;


// TODO make constants for beacon settings
