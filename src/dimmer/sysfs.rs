use crate::{DimError, Dimmer};

pub(crate) const SYS_BACKLIGHT_PREFIX: &str = "/sys/class/backlight/intel_backlight";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Failed to open sysfs brightness file: {0}")]
    FileOpen(#[from] std::io::Error),
}

pub struct Sysfs<W: std::io::Write> {
    f: W,
}

impl<W: std::io::Write> Sysfs<W> {
    pub fn new() -> Result<Sysfs<std::fs::File>, Error> {
        let p = std::path::PathBuf::from(SYS_BACKLIGHT_PREFIX).join("brightness");
        let f = std::fs::File::create(p)?;
        Ok(Sysfs { f })
    }
}

impl<W: std::io::Write> Dimmer for Sysfs<W> {
    fn set(&mut self, brightness: crate::Brightness) -> Result<(), DimError> {
        write!(self.f, "{brightness}")?;
        Ok(())
    }
}
