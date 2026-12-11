use crate::DimError;

#[derive(Debug, PartialEq)]
pub(crate) enum ChangeDirection {
    Increase,
    Decrease,
    Absolute,
}

#[derive(Debug, PartialEq)]
pub(crate) enum Magnitude {
    Percentage(f32),
    Absolute(u32),
}

#[derive(Debug, PartialEq)]
pub(crate) struct Change {
    pub(crate) direction: ChangeDirection,
    pub(crate) magnitude: Magnitude,
}

impl std::str::FromStr for Change {
    type Err = DimError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let (direction, magnitude) = if let Some(value) = input.strip_prefix('+') {
            (ChangeDirection::Increase, value)
        } else if let Some(value) = input.strip_prefix('-') {
            (ChangeDirection::Decrease, value)
        } else {
            (ChangeDirection::Absolute, input)
        };

        if let Some(percentage) = magnitude.strip_suffix("%") {
            let percentage = percentage.parse::<f32>()?;
            if percentage > 100.0 {
                return Err(DimError::InvalidPercentage);
            }
            Ok(Change {
                direction,
                magnitude: Magnitude::Percentage(percentage),
            })
        } else {
            let magnitude = magnitude.parse::<u32>()?;
            Ok(Change {
                direction,
                magnitude: Magnitude::Absolute(magnitude),
            })
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn parse_change_inc_pct() {
        assert_eq!(
            Change {
                direction: ChangeDirection::Increase,
                magnitude: Magnitude::Percentage(10.0)
            },
            Change::from_str("+10%").unwrap()
        );
    }

    #[test]
    fn parse_change_dec_pct() {
        assert_eq!(
            Change {
                direction: ChangeDirection::Decrease,
                magnitude: Magnitude::Percentage(10.0)
            },
            Change::from_str("-10%").unwrap()
        );
    }

    #[test]
    fn parse_change_abs_pct() {
        assert_eq!(
            Change {
                direction: ChangeDirection::Absolute,
                magnitude: Magnitude::Percentage(10.0)
            },
            Change::from_str("10%").unwrap()
        );
    }

    #[test]
    fn parse_change_inc_abs() {
        assert_eq!(
            Change {
                direction: ChangeDirection::Increase,
                magnitude: Magnitude::Absolute(10)
            },
            Change::from_str("+10").unwrap()
        );
    }

    #[test]
    fn parse_change_dec_abs() {
        assert_eq!(
            Change {
                direction: ChangeDirection::Decrease,
                magnitude: Magnitude::Absolute(10)
            },
            Change::from_str("-10").unwrap()
        );
    }

    #[test]
    fn parse_change_abs_abs() {
        assert_eq!(
            Change {
                direction: ChangeDirection::Absolute,
                magnitude: Magnitude::Absolute(10)
            },
            Change::from_str("10").unwrap()
        );
    }
}
