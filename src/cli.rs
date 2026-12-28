use clap::Parser;
use humantime::Duration;
use std::path::PathBuf;

#[cfg(feature = "dbus")]
const DEFAULT_DIMMER: &str = "dbus";
#[cfg(not(feature = "dbus"))]
const DEFAULT_DIMMER: &str = "sysfs";

#[derive(clap::ValueEnum, Clone, Debug)]
pub(crate) enum Dimmer {
    Sysfs,
    #[cfg(feature = "dbus")]
    Dbus,
    #[cfg(feature = "ddc")]
    Ddc,
}

#[derive(Debug, Parser)]
/// Smoothly control your screen's brightness
///
/// ## Examples
///
/// Show the current brightness
///
/// `dim`
///
/// Increase the brightness by 10%
///
/// `dim +10%`
///
/// Decrease the brightness by 10%
///
/// `dim -10%`
///
/// Save the current brightness
///
/// dim --save
///
/// Dim the screen to 30% brightness over 3 seconds, storing the current brightness in the
/// statefile:
///
/// `dim --save --duration 3s 30%`
///
/// Restore the screen to the previously saved brightness, using 2 seconds:
///
/// `dim --restore --duration 2s`
pub(crate) struct Args {
    /// How to change the brightness
    #[arg(long, value_enum, default_value = DEFAULT_DIMMER)]
    pub(crate) backend: Dimmer,

    /// The state file is used to save the current brightness, so we can later restore it.
    #[arg(long, hide_short_help = true)]
    pub(crate) state_file: Option<PathBuf>,

    /// How long it should take for the screen to go from it's current
    /// brightness to zero brightness.
    #[arg(long, default_value = "330ms")]
    pub(crate) duration: Duration,

    /// How many times per second the brightness will be updated.
    #[arg(long, default_value = "60")]
    pub(crate) framerate: u32,

    /// Save the current brightness to the statefile.
    #[arg(long, short)]
    pub(crate) save: bool,

    /// Restore previously saved brightness from the statefile.
    #[arg(long, short)]
    pub(crate) restore: bool,

    /// The brightness to target. Can either be an absolute value between 0 and the value in the
    /// file at `max-brightness-path`, or an percentage (e.g. "0%" to "100%").
    #[arg(allow_hyphen_values = true)]
    pub(crate) target_str: Option<String>,
}
