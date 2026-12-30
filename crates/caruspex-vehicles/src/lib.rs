//! VIN decoding and the vehicle catalog.

#![forbid(unsafe_code)]

pub mod anatomy;
pub mod catalog;
pub mod defects;
pub mod engines;
mod frames;
pub mod moto;
mod names;
mod rebadged;
pub mod recalls;
pub mod shapes;
pub mod truck;
#[rustfmt::skip]
mod generated {
    pub(crate) mod catalog;
    pub(crate) mod dimensions;
    pub(crate) mod engines;
    pub(crate) mod names_zh;
    pub(crate) mod shapes;
}
pub mod vehicles;
pub mod vin;
mod vin_models;
