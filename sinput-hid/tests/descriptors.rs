//! Descriptor compatibility tests.

use sinput_hid::descriptors::{
    CONFIGURATION_DESCRIPTOR, DEFAULT_PRODUCT_ID, DEFAULT_VENDOR_ID, DEVICE_DESCRIPTOR,
    HID_REPORT_DESCRIPTOR,
};

#[test]
fn descriptors_match_the_upstream_profile_metadata() {
    assert_eq!(DEVICE_DESCRIPTOR.len(), 18);
    assert_eq!(
        u16::from_le_bytes([DEVICE_DESCRIPTOR[8], DEVICE_DESCRIPTOR[9]]),
        DEFAULT_VENDOR_ID
    );
    assert_eq!(
        u16::from_le_bytes([DEVICE_DESCRIPTOR[10], DEVICE_DESCRIPTOR[11]]),
        DEFAULT_PRODUCT_ID
    );

    assert_eq!(HID_REPORT_DESCRIPTOR.len(), 139);
    assert!(
        HID_REPORT_DESCRIPTOR
            .windows(2)
            .any(|bytes| bytes == [0x85, 0x01])
    );
    assert!(
        HID_REPORT_DESCRIPTOR
            .windows(2)
            .any(|bytes| bytes == [0x85, 0x02])
    );
    assert!(
        HID_REPORT_DESCRIPTOR
            .windows(2)
            .any(|bytes| bytes == [0x85, 0x03])
    );

    assert_eq!(CONFIGURATION_DESCRIPTOR.len(), 41);
    assert_eq!(
        u16::from_le_bytes([CONFIGURATION_DESCRIPTOR[25], CONFIGURATION_DESCRIPTOR[26]]),
        139_u16
    );
}
