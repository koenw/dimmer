use thiserror::Error;

mod brightness;
pub use brightness::*;
mod change;
pub mod dimmer;
pub use dimmer::Dimmer;

#[cfg(feature = "ddc")]
pub mod ddc;

// The cli module is actually not used in this crate, only in build.rs and the dimmer executable,
// where it is included using `include!`. It is mostly included here for code-checking purposes.
pub(crate) mod cli;

#[derive(Error, Debug)]
pub enum DimError {
    #[error("Invalid percentage given by user")]
    InvalidPercentage,
    #[error("Failed to parse invalid Brightness")]
    InvalidBrightness(#[from] std::num::ParseIntError),
    #[error("Failed to read/write file: {0}")]
    IOError(#[from] std::io::Error),
    #[cfg(feature = "dbus")]
    #[error("Failed to send dbus message: {0}")]
    Dbus(#[from] dbus::Error),
    #[error("Failed to open file: {0}")]
    FileNotFound(String),
    #[cfg(feature = "ddc")]
    #[error("Failed to iterate DDC displays: {0}")]
    DdcDisplayList(#[from] ddc::DDCError),
    #[cfg(feature = "ddc")]
    #[error("Failed to open DDC display: {0}")]
    DdcOpenDisplay(ddc::DDCError),
    #[cfg(feature = "ddc")]
    #[error("Failed to set value over DDC: {0}")]
    DdcSetValue(ddc::DDCError),
    #[error("Invalid brightness value (overflow?): {0}")]
    DdcInvalidBrightness(Brightness),
    #[error("No DDC display detected")]
    DdcNoDisplay,
}

impl From<std::num::ParseFloatError> for DimError {
    fn from(_: std::num::ParseFloatError) -> DimError {
        DimError::InvalidPercentage
    }
}
