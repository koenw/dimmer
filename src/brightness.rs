use crate::change::*;
use crate::DimError;
use std::io::Write;
use std::ops::{Add, Deref, Sub};
use std::path::Path;
use std::str::FromStr;

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
pub struct Brightness(u32);

impl Brightness {
    pub(crate) fn new(value: u32) -> Brightness {
        Brightness(value)
    }

    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Brightness, DimError> {
        let path = path.as_ref();
        let res = std::fs::read_to_string(path)?.trim().parse()?;
        Ok(res)
    }

    fn write_file(&self, f: impl AsRef<Path>) -> Result<(), DimError> {
        let mut f = std::fs::File::create(f.as_ref())?;
        write!(f, "{}", self)?;
        Ok(())
    }

    pub fn save(&self, state_file: impl AsRef<Path>) -> Result<(), DimError> {
        self.write_file(state_file)
    }

    pub(crate) fn parse(
        input: &str,
        current: Brightness,
        max: Brightness,
    ) -> Result<Brightness, DimError> {
        let change = Change::from_str(input)?;

        match change {
            Change {
                direction: ChangeDirection::Increase,
                magnitude: Magnitude::Percentage(percentage),
            } => {
                let fraction = (current.0 as f32 / 100.0) * percentage;
                let fraction = if fraction < 1. { 1. } else { fraction };
                Ok(Brightness(std::cmp::min(
                    (current.0 as f32 + fraction) as u32,
                    max.0,
                )))
            }
            Change {
                direction: ChangeDirection::Decrease,
                magnitude: Magnitude::Percentage(percentage),
            } => {
                let fraction = (current.0 as f32 / 100.0) * percentage;
                Ok(Brightness(std::cmp::max(
                    (current.0 as f32 - fraction) as u32,
                    1,
                )))
            }
            Change {
                direction: ChangeDirection::Absolute,
                magnitude: Magnitude::Percentage(percentage),
            } => Ok(Brightness(((percentage / 100.0) * max.0 as f32) as u32)),
            Change {
                direction: ChangeDirection::Increase,
                magnitude: Magnitude::Absolute(value),
            } => Ok(Brightness(std::cmp::min(current.0 + value, max.0))),
            Change {
                direction: ChangeDirection::Decrease,
                magnitude: Magnitude::Absolute(value),
            } => Ok(Brightness(std::cmp::max(current.0 - value, 1))),
            Change {
                direction: ChangeDirection::Absolute,
                magnitude: Magnitude::Absolute(value),
            } => Ok(Brightness(std::cmp::min(value, max.0))),
        }
    }
}

impl Deref for Brightness {
    type Target = u32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::fmt::Display for Brightness {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for Brightness {
    type Err = DimError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Ok(input.parse::<u32>().map(Brightness)?)
    }
}

impl Add<u32> for Brightness {
    type Output = Brightness;

    fn add(self, other: u32) -> Brightness {
        Brightness(self.0 + other)
    }
}

impl Sub<u32> for Brightness {
    type Output = Brightness;

    fn sub(self, other: u32) -> Brightness {
        Brightness(self.0 - other)
    }
}

impl std::ops::Div for Brightness {
    type Output = f32;

    fn div(self, other: Brightness) -> Self::Output {
        self.0 as f32 / other.0 as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_brightness_1pct() {
        assert_eq!(
            Brightness::parse("1%", Brightness(100), Brightness(100)).unwrap(),
            Brightness(1)
        );

        assert_eq!(
            Brightness::parse("1%", Brightness(100), Brightness(496)).unwrap(),
            Brightness(4)
        );

        assert_eq!(
            Brightness::parse("1%", Brightness(100), Brightness(12345342)).unwrap(),
            Brightness(123453)
        );
    }

    #[test]
    fn parse_brightness_minus_1pct() {
        assert_eq!(
            Brightness::parse("-1%", Brightness(100), Brightness(100)).unwrap(),
            Brightness(99)
        );

        assert_eq!(
            Brightness::parse("-15%", Brightness(2), Brightness(100)).unwrap(),
            Brightness(1)
        );

        assert_eq!(
            Brightness::parse("-1%", Brightness(200), Brightness(500)).unwrap(),
            Brightness(198)
        );

        assert_eq!(
            Brightness::parse("-1%", Brightness(12345342), Brightness(123453420)).unwrap(),
            Brightness(12221889)
        );
    }

    #[test]
    fn parse_brightness_plus_1pct() {
        assert_eq!(
            Brightness::parse("+1%", Brightness(100), Brightness(100)).unwrap(),
            Brightness(100)
        );

        assert_eq!(
            Brightness::parse("+1%", Brightness(200), Brightness(500)).unwrap(),
            Brightness(202)
        );

        assert_eq!(
            Brightness::parse("+15%", Brightness(0), Brightness(123498794)).unwrap(),
            Brightness(1)
        );

        assert_eq!(
            Brightness::parse("+1%", Brightness(12345342), Brightness(123453420)).unwrap(),
            Brightness(12468795)
        );
    }

    #[test]
    fn parse_brightness_100pct() {
        assert_eq!(
            Brightness::parse("100%", Brightness(100), Brightness(100)).unwrap(),
            Brightness(100)
        );

        assert_eq!(
            Brightness::parse("100%", Brightness(100), Brightness(496)).unwrap(),
            Brightness(496)
        );

        assert_eq!(
            Brightness::parse("100%", Brightness(100), Brightness(12345342)).unwrap(),
            Brightness(12345342)
        );
    }

    #[test]
    fn parse_brightness_abs() {
        assert_eq!(
            Brightness::parse("100", Brightness(100), Brightness(100)).unwrap(),
            Brightness(100)
        );
        assert_eq!(
            Brightness::parse("10", Brightness(100), Brightness(100)).unwrap(),
            Brightness(10)
        );
        assert_eq!(
            Brightness::parse("101", Brightness(100), Brightness(100)).unwrap(),
            Brightness(100)
        );
    }
}
