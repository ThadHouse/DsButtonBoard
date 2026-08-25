use crate::DeviceConfig;

/// Result of normalizing a device configuration.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConfigStatus {
    /// The configuration was already valid.
    Ok,
    /// At least one value was replaced with a safe default.
    Sanitized,
}

impl DeviceConfig {
    /// Normalizes values that the SINPUT protocol cannot advertise.
    ///
    /// This matches the C library's polling-period behavior: values below 125
    /// microseconds are replaced with 8,000 microseconds. Device sub-product
    /// values are limited to the five bits available in the feature report.
    pub fn normalize(&mut self) -> ConfigStatus {
        let mut sanitized = false;

        if self.polling_rate_us < 125 {
            self.polling_rate_us = 8_000;
            sanitized = true;
        }

        if self.sub_product > 0x1f {
            self.sub_product &= 0x1f;
            sanitized = true;
        }

        if sanitized {
            ConfigStatus::Sanitized
        } else {
            ConfigStatus::Ok
        }
    }
}
