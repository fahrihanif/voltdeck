//! Device model, driver trait and battery math; no OS code.
#![forbid(unsafe_code)]

/// Battery level 0..=100. Private field: an out-of-range value cannot be constructed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Percent(u8);

impl Percent {
    /// Returns `None` if `v` is above 100.
    pub const fn new(v: u8) -> Option<Self> {
        if v <= 100 { Some(Self(v)) } else { None }
    }

    /// The level, always in 0..=100.
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// Charging status as reported by the device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChargeState {
    /// Running on battery.
    Discharging,
    /// Plugged in and charging.
    Charging,
    /// Plugged in, battery full.
    Full,
    /// The report carries no charge information.
    Unknown,
}

/// One decoded battery report. Timestamps and "asleep/off" (FR-6) are added by the
/// poller, not the parser: a parser only knows the bytes it was given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reading {
    /// Battery level.
    pub level: Percent,
    /// Charging status.
    pub charge: ChargeState,
}

/// HID identity used to pick a driver (FR-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HidId {
    /// USB vendor id.
    pub vendor_id: u16,
    /// USB product id.
    pub product_id: u16,
    /// HID usage page.
    pub usage_page: u16,
    /// HID usage.
    pub usage: u16,
}

/// A HID battery protocol driver.
pub trait Driver: Send + Sync {
    /// Stable id for logs and settings, e.g. "logitech-hidpp20".
    fn name(&self) -> &'static str;
    /// Whether this driver handles the device with the given identity.
    fn matches(&self, id: &HidId) -> bool;
    /// The only output reports the I/O layer may ever send for this driver (PRD §8.2).
    /// `'static` data on purpose: a query cannot be built from runtime or device input.
    /// Empty = listen-only driver.
    fn battery_queries(&self) -> &'static [&'static [u8]];
    /// Must delegate to the module's pure `parse` fn.
    fn parse(&self, report: &[u8]) -> Option<Reading>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_bounds() {
        assert_eq!(Percent::new(0).map(Percent::get), Some(0));
        assert_eq!(Percent::new(100).map(Percent::get), Some(100));
        assert_eq!(Percent::new(101), None);
        assert_eq!(Percent::new(255), None);
    }

    struct Fake;
    impl Driver for Fake {
        fn name(&self) -> &'static str {
            "fake"
        }
        fn matches(&self, id: &HidId) -> bool {
            id.vendor_id == 1
        }
        fn battery_queries(&self) -> &'static [&'static [u8]] {
            &[&[0x01, 0x02]]
        }
        fn parse(&self, report: &[u8]) -> Option<Reading> {
            Some(Reading {
                level: Percent::new(*report.first()?)?,
                charge: ChargeState::Unknown,
            })
        }
    }

    fn assert_send_sync<T: Send + Sync + ?Sized>() {}

    #[test]
    fn driver_is_object_safe_send_sync() {
        assert_send_sync::<dyn Driver>();
        let d: Box<dyn Driver> = Box::new(Fake);
        assert_eq!(d.name(), "fake");
        assert_eq!(d.battery_queries(), &[&[1u8, 2][..]]);
        let id = HidId {
            vendor_id: 1,
            product_id: 0,
            usage_page: 0,
            usage: 0,
        };
        assert!(d.matches(&id));
        assert_eq!(d.parse(&[42]).map(|r| r.level.get()), Some(42));
        assert_eq!(d.parse(&[]), None);
    }
}
