//! VIN decoding and the vehicle catalog.

#![forbid(unsafe_code)]

pub mod anatomy;
pub mod catalog;
pub mod defects;
pub mod engines;
mod frames;
pub mod moto;
mod rebadged;
pub mod recalls;
pub mod shapes;
pub mod truck;
#[rustfmt::skip]
mod generated {
    pub mod catalog;
    pub mod dimensions;
    pub mod engines;
    pub mod shapes;
}
pub mod vehicles;
pub mod vin;
mod vin_models;
