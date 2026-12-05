//! Kani proof harnesses. Built only under `cargo kani`.
//!
//! Each harness runs over every input of its type, not over sampled values.

use crate::register_address::{RegisterAddress8, RegisterAddress16};

/// An 8-bit register address keeps every value.
#[kani::proof]
fn register_address8_keeps_value() {
    let value: u8 = kani::any();
    assert_eq!(
        RegisterAddress8::new(value).into_inner(),
        value,
        "an 8-bit address must not mask any bit"
    );
}

/// Narrowing a 16-bit address succeeds exactly for values below 256.
#[kani::proof]
fn register_address_narrowing_matches_range() {
    let value: u16 = kani::any();
    let narrow = RegisterAddress8::try_from(RegisterAddress16::new(value));
    assert_eq!(
        narrow.is_ok(),
        value <= u16::from(u8::MAX),
        "narrowing must fail exactly above 255"
    );
}

/// A 7-bit device address never exceeds 127.
#[cfg(feature = "i2c")]
#[kani::proof]
fn device_address7_is_seven_bits() {
    let value: u8 = kani::any();
    let address = crate::i2c::DeviceAddress7::new(value);
    assert!(
        address.into_inner() <= 0x7F,
        "a 7-bit address must stay below 128"
    );
}
