//! Property tests of the address newtypes: masking and the width conversions.

use hardware_registers::register_address::{RegisterAddress8, RegisterAddress16};
use proptest::prelude::*;

#[cfg(feature = "i2c")]
use hardware_registers::i2c::{DeviceAddress7, DeviceAddress10};

proptest! {
    /// An 8-bit register address keeps every value.
    #[test]
    fn register_address8_keeps_value(value: u8) {
        prop_assert_eq!(RegisterAddress8::new(value).into_inner(), value);
    }

    /// Widening an 8-bit address and narrowing it again returns the original.
    #[test]
    fn register_address_widen_then_narrow_roundtrips(value: u8) {
        let wide = RegisterAddress16::from(RegisterAddress8::new(value));
        let narrow = RegisterAddress8::try_from(wide).map(RegisterAddress8::into_inner);
        prop_assert_eq!(narrow, Ok(value));
    }

    /// Narrowing succeeds exactly for values that fit in 8 bits.
    #[test]
    fn register_address_narrow_fails_above_u8(value: u16) {
        let narrow = RegisterAddress8::try_from(RegisterAddress16::new(value));
        prop_assert_eq!(narrow.is_ok(), u8::try_from(value).is_ok());
    }
}

#[cfg(feature = "i2c")]
proptest! {
    /// A 7-bit device address keeps only the lower 7 bits.
    #[test]
    fn device_address7_masks_to_seven_bits(value: u8) {
        prop_assert_eq!(DeviceAddress7::new(value).into_inner(), value & 0x7F);
    }

    /// A 10-bit device address keeps only the lower 10 bits.
    #[test]
    fn device_address10_masks_to_ten_bits(value: u16) {
        prop_assert_eq!(DeviceAddress10::new(value).into_inner(), value & 0x03FF);
    }

    /// Narrowing a 10-bit address succeeds exactly for values below 128.
    #[test]
    fn device_address_narrow_fails_above_127(value: u16) {
        let wide = DeviceAddress10::new(value);
        let narrow = DeviceAddress7::try_from(wide);
        prop_assert_eq!(narrow.is_ok(), wide.into_inner() < 128);
    }
}
