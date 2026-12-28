use crate::{Brightness, DimError};

mod sysfs;
pub use crate::dimmer::sysfs::Sysfs;

const MIN_STEP_SIZE: u32 = 1;

#[cfg(feature = "dbus")]
mod dbus;
#[cfg(feature = "dbus")]
pub use crate::dimmer::dbus::Dbus;

#[cfg(feature = "ddc")]
mod ddc;
#[cfg(feature = "ddc")]
pub use crate::dimmer::ddc::Ddc;

pub trait Dimmer {
    fn set(&mut self, brightness: Brightness) -> Result<(), DimError>;

    fn transition(
        &mut self,
        target: Brightness,
        duration: std::time::Duration,
        framerate: u32,
    ) -> Result<(), DimError> {
        let total_frames = (duration.as_secs_f32() * framerate as f32).floor() as u32;
        let current = self.current()?;
        let maximum = self.maximum()?;
        let target = if target > maximum { maximum } else { target };

        let (step_size, dimming): (u32, bool) = match (*target, *current) {
            (t, o) if t > o => ((t - o) / total_frames, false),
            (t, o) if o > t => ((o - t) / total_frames, true),
            (_t, _o) => return Ok(()),
        };

        let step_size = if step_size < MIN_STEP_SIZE {
            MIN_STEP_SIZE
        } else {
            step_size
        };

        let mut brightness = current;
        for _i in 0..total_frames {
            if dimming {
                // Brightness is going down
                if *brightness < step_size {
                    // ... and we're already (almost) dark, so we'll set it to 0
                    brightness = Brightness::new(0);
                } else {
                    brightness = brightness - step_size;
                }
            } else if *(target - *brightness) < step_size {
                // Brightness is going up. We're already very close and don't want to overshoot
                brightness = target;
            } else {
                // Brightness is going up
                brightness = brightness + step_size;
            }

            self.set(brightness)?;
            std::thread::sleep(std::time::Duration::from_millis(1000 / framerate as u64));
        }
        Ok(())
    }

    fn current_and_maximum(&self) -> Result<(Brightness, Brightness), DimError> {
        let current = self.current()?;
        let maximum = self.maximum()?;
        Ok((current, maximum))
    }

    fn current(&self) -> Result<Brightness, DimError> {
        Brightness::from_file(
            std::path::PathBuf::from(sysfs::SYS_BACKLIGHT_PREFIX).join("actual_brightness"),
        )
    }

    fn maximum(&self) -> Result<Brightness, DimError> {
        Brightness::from_file(
            std::path::PathBuf::from(sysfs::SYS_BACKLIGHT_PREFIX).join("max_brightness"),
        )
    }

    fn parse_target(&self, target: &str) -> Result<Brightness, DimError> {
        Brightness::parse(target, self.current()?, self.maximum()?)
    }
}
