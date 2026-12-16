//! Bluetooth GATT Battery Level characteristic (0x2A19).

use voltdeck_core::{ChargeState, Percent, Reading};

/// Decodes a Battery Level value: exactly one `uint8` in 0..=100
/// (GATT Specification Supplement, Battery Level). Anything else is `None`.
pub fn parse(report: &[u8]) -> Option<Reading> {
    let [v] = report else { return None };
    Some(Reading {
        level: Percent::new(*v)?,
        charge: ChargeState::Unknown,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level(b: &[u8]) -> Option<u8> {
        parse(b).map(|r| r.level.get())
    }

    #[test]
    fn valid() {
        assert_eq!(level(&[0]), Some(0));
        assert_eq!(level(&[57]), Some(57));
        assert_eq!(level(&[100]), Some(100));
        assert_eq!(parse(&[57]).map(|r| r.charge), Some(ChargeState::Unknown));
    }

    #[test]
    fn rejected() {
        assert_eq!(parse(&[]), None);
        assert_eq!(parse(&[101]), None);
        assert_eq!(parse(&[255]), None);
        assert_eq!(parse(&[50, 0]), None);
    }
}
