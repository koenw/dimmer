#![cfg(feature = "ddc")]

use crate::{ddc, Brightness, DimError, Dimmer};

pub struct Ddc(ddc::DDCClient);

impl Ddc {
    pub fn new() -> Result<Self, DimError> {
        Ok(Ddc(ddc::DDCClient::new()))
    }
}

impl Dimmer for Ddc {
    fn set(&mut self, brightness: Brightness) -> Result<(), DimError> {
        for display in self.0.displays()? {
            match display {
                Ok(mut display) => {
                    // if let Err(e) = display.set_brightness(100) {
                    if let Err(e) = display.set_brightness(
                        (*brightness)
                            .try_into()
                            .map_err(|_e| DimError::DdcInvalidBrightness(brightness))?,
                    ) {
                        return Err(DimError::DdcSetValue(e));
                    } else {
                        continue;
                    }
                }
                Err(e) => return Err(DimError::DdcOpenDisplay(e)),
            }
        }
        Ok(())
    }

    fn transition(
        &mut self,
        target: Brightness,
        _duration: std::time::Duration,
        _framerate: u32,
    ) -> Result<(), DimError> {
        self.set(target)
    }

    fn current_and_maximum(&self) -> Result<(Brightness, Brightness), DimError> {
        let value: ddc::VcpValue = self
            .0
            .displays()?
            .map(|d| d?.get_vcp_value(ddc::VcpFeature::Brightness))
            .nth(1)
            .expect("No Display found")?;

        Ok((
            Brightness::new(value.current.into()),
            Brightness::new(value.maximum.into()),
        ))
    }

    fn current(&self) -> Result<Brightness, DimError> {
        if cfg!(debug_assertions) {
            eprintln!("Dimmer.current() called on DDC display, this is ineficient. Please use Dimmer.current_and_maximum instead.");
        }
        // Ok(self.current_and_maximum()?.0)
        // Only absolute values work for now :P
        // TODO: Fix properly
        Ok(Brightness::new(50))
    }

    fn maximum(&self) -> Result<Brightness, DimError> {
        if cfg!(debug_assertions) {
            eprintln!("Dimmer.current() called on DDC display, this is ineficient. Please use Dimmer.current_and_maximum instead.");
        }
        // Ok(self.current_and_maximum()?.1)
        //
        // DDC displays seem to be using percentage values, so this works for now...
        // TODO: Fix properly
        Ok(Brightness::new(100))
    }
}
