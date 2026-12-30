//! Vehicle dimensions in metres. X offsets are relative to the car centre.
//! Pitch includes the coupling gap. The side artwork exaggerates height.
pub mod passenger {
    pub const CAR_LENGTH: f64 = 41.;
    pub const CAR_CENTERS: [f64; 3] = [-CAR_LENGTH, 0., CAR_LENGTH];
    pub const HALF_BODY: f64 = 20.;
    pub const HALF_WIDTH: f64 = 1.6;
    pub const HEIGHT: f32 = 5.;
    pub const WHEEL_RADIUS: f64 = 0.53;
    pub const AXLES: [f64; 4] = [-16.1, -12.45, 11.85, 15.5];
    pub const DOOR_OFFSETS: [f64; 2] = [-12., 12.];
    pub const HALF_DOOR: f64 = 1.65;
}

pub mod freight {
    pub const HALF_LENGTH: f64 = 9.;
    pub const HALF_WIDTH: f64 = 1.55;
    pub const BOGIE: f64 = 5.8;
}
