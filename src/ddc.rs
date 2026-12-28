#![cfg(feature = "ddc")]
//! ```
//! use dimmer::ddc::DDCClient;
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!   let client = DDCClient::default();
//!
//!   for display in client.displays()? {
//!     if let Ok(mut display) = display {
//!       println!(
//!           "Setting brightness for {}, {}, {}",
//!           display.model(),
//!           display.sn(),
//!           display.mfg_id()
//!       );
//!       display.set_brightness(100)?;
//!     }
//!   }
//!   Ok(())
//! }
//! ```

use std::borrow::Cow;
use std::cmp::min;

use ddcutil_bindings::*;

#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
#[repr(u8)]
/// Represents a particular feature of the [`Display`] that can be configured through
/// [`DDC`](https://en.wikipedia.org/wiki/Display_Data_Channel), like brightness or contrast.
pub enum VcpFeature {
    Brightness = 0x10,
    Contrast = 0x12,
}

#[non_exhaustive]
pub struct VcpValue {
    pub current: u16,
    pub maximum: u16,
}

impl std::fmt::Display for VcpFeature {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            VcpFeature::Brightness => {
                write!(f, "brightness")
            }
            VcpFeature::Contrast => {
                write!(f, "contrast")
            }
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
/// Errors returned by the [`DDCClient`].
pub enum DDCError {
    #[error("Failed to get display list (ddc error {0})")]
    GetDisplayList(i32),
    #[error("Failed to open display (ddc error {0})")]
    OpenDisplay(i32),
    #[error("Failed to set value (ddc error {0})")]
    SetValue(i32),
    #[error("Failed to get value (ddc error {0})")]
    GetValue(i32),
}

#[non_exhaustive]
/// DCCClient, a.k.a. *Display Data Channel Client* speaks (part of) the [`Display Data
/// Channel`](https://en.wikipedia.org/wiki/Display_Data_Channel) protocol(s) to query and
/// configure external displays.
///
/// ```
/// use dimmer::ddc::{DDCClient, Display};
///
/// let ddcclient = DDCClient::default();
/// let displays: Vec<Display> = ddcclient.displays().unwrap().filter_map(|e| e.ok()).collect();
/// ```
pub struct DDCClient {}

impl std::default::Default for DDCClient {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> DDCClient {
    /// ```
    /// use dimmer::ddc::DDCClient;
    /// let ddcclient = DDCClient::new();
    /// ```
    pub fn new() -> Self {
        Self {}
    }

    /// Returns [`DisplayIterator`], an [`Iterator`] over [`Display`]s.
    ///
    /// ```
    /// use dimmer::ddc::DDCClient;
    ///
    /// let ddc = DDCClient::default();
    /// for display in ddc.displays().expect("displays to be iterable") {
    ///     println!("Got display {}", display.expect("display to be OK").model());
    /// }
    /// ```
    pub fn displays(&'a self) -> Result<DisplayIterator<'a>, DDCError> {
        let mut dlist = std::ptr::null_mut();
        let rc = unsafe { ddca_get_display_info_list2(*IncludeInvalidDisplays(false), &mut dlist) };
        if rc < 0 {
            return Err(DDCError::GetDisplayList(rc));
        }

        let total = unsafe { (*dlist).ct as usize };
        let dlist: &[DDCA_Display_Info] = unsafe { (*dlist).info.as_slice(total) };

        Ok(DisplayIterator {
            idx: 0,
            total,
            dlist,
        })
    }
}

#[non_exhaustive]
#[derive(Clone)]
/// [`Display`] represents an external display we found on the I2C or USB bus.
///
/// Obtained from the [`DDCClient::displays()`] [`Iterator`].
pub struct Display {
    // Mfd from EDID, maxumum 3 characters
    mfg_id: [u8; 4],
    // Model from EDID, maximum 13 characters
    model: [u8; 14], // Converted from i8
    // Serial number from EDID, maximum 13 charaters
    sn: [u8; 14],
    // Product code
    product_code: u16,
    // USB bus number
    usb_bus: Option<i32>,
    // USB device number
    usb_device: Option<i32>,
    // Display handle, passed to ddcutil to control the display
    dh: DDCA_Display_Handle,
}

impl std::fmt::Debug for Display {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{} (s/n: {}) @ {}", self.model(), self.sn(), self.path())
    }
}

impl Display {
    /// Returns a new [`Display`] from the given [`DDCA_Display_Info`] and [`DDCA_Display_Handle`].
    fn new(dinfo: DDCA_Display_Info, dh: DDCA_Display_Handle) -> Self {
        let bus = if dinfo.usb_bus != 0 {
            Some(dinfo.usb_bus)
        } else {
            None
        };
        let dev = if dinfo.usb_device != 0 {
            Some(dinfo.usb_device)
        } else {
            None
        };
        Display {
            model: dinfo.model_name.map(|e| e as u8),
            mfg_id: dinfo.mfg_id.map(|e| e as u8),
            product_code: dinfo.product_code,
            sn: dinfo.sn.map(|e| e as u8),
            usb_bus: bus,
            usb_device: dev,
            dh,
        }
    }

    /// Set the given [`VcpFeature`] (e.g. `Brightness` or `Contrast`) to the given value.
    fn set_vcp_value(&mut self, feature: VcpFeature, value: u8) -> Result<(), DDCError> {
        // Verification costs time and the benefit is unclear to me.
        unsafe { ddca_enable_verify(false) };

        match unsafe { ddca_set_non_table_vcp_value(self.dh, feature as u8, 0, value) } {
            n if n < 0 => Err(DDCError::SetValue(n)),
            _ => Ok(()),
        }
    }

    pub fn get_vcp_value(&self, feature: VcpFeature) -> Result<VcpValue, DDCError> {
        let mut value: DDCA_Non_Table_Vcp_Value = DDCA_Non_Table_Vcp_Value {
            mh: 0,
            ml: 0,
            sh: 0,
            sl: 0,
        };
        let rc = unsafe { ddca_get_non_table_vcp_value(self.dh, feature as u8, &mut value) };
        if rc < 0 {
            return Err(DDCError::GetValue(rc));
        }
        #[allow(arithmetic_overflow)]
        let current: u16 = ((value.sh << 8_u8) | value.sl).into();
        #[allow(arithmetic_overflow)]
        let maximum: u16 = ((value.mh << 8_u8) | value.ml).into();
        Ok(VcpValue { current, maximum })
    }

    /// Set the brightness of the display to the given percentage (of the display's maxiumum)
    pub fn set_brightness(&mut self, percentage: u8) -> Result<(), DDCError> {
        self.set_vcp_value(VcpFeature::Brightness, min(100, percentage))
    }

    pub fn path<'a>(&'a self) -> Cow<'a, str> {
        // String::from_utf8_lossy(self.connection.number)
        todo!()
    }

    /// The [`Display`]'s model name, e.g. 'LG ULTRAWIDE' or whatever. Should be <= 13 characters.
    pub fn model<'a>(&'a self) -> Cow<'a, str> {
        String::from_utf8_lossy(&self.model)
    }

    /// The [`Display`]'s serial number, e.g. '120985DSLKFJSF' or whatever. Should be <= 13 characters.
    pub fn sn<'a>(&'a self) -> Cow<'a, str> {
        String::from_utf8_lossy(&self.sn)
    }

    /// The [`Display`]'s manufacturer's ID. Should be <= 3 characters.
    pub fn mfg_id<'a>(&'a self) -> Cow<'a, str> {
        String::from_utf8_lossy(&self.mfg_id)
    }

    /// The [`Display`]'s product code.
    pub fn product_code(&self) -> u16 {
        self.product_code
    }

    /// If thef
    pub fn usb_bus(&self) -> Option<i32> {
        self.usb_bus
    }

    pub fn usb_device(&self) -> Option<i32> {
        self.usb_device
    }
}

impl Drop for Display {
    fn drop(&mut self) {
        unsafe { ddca_close_display(self.dh) };
    }
}

/// An [`Iterator`] over detected external [`Display`]s. This is the most straight-forward way to
/// get access to an [`Display`].
pub struct DisplayIterator<'a> {
    idx: usize,
    dlist: &'a [DDCA_Display_Info],
    total: usize,
}

impl<'a> std::iter::Iterator for DisplayIterator<'a> {
    type Item = Result<Display, DDCError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.idx >= self.total {
            return None;
        }
        let dinfo = self.dlist[self.idx];
        self.idx += 1;
        let mut dh = std::ptr::null_mut();
        let rc = unsafe { ddca_open_display2(dinfo.dref, false, &mut dh) };
        if rc < 0 {
            return Some(Err(DDCError::OpenDisplay(rc)));
        };
        Some(Ok(Display::new(dinfo, dh)))
    }
}

struct IncludeInvalidDisplays(bool);

impl std::ops::Deref for IncludeInvalidDisplays {
    type Target = bool;

    fn deref(&self) -> &bool {
        &self.0
    }
}
