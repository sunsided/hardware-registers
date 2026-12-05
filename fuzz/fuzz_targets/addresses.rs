//! Fuzzes the address newtypes with arbitrary bytes.
//!
//! No input may panic. Masking keeps the value in range, and a narrowing conversion succeeds
//! exactly when the value fits.

#![no_main]

use hardware_registers::i2c::{DeviceAddress7, DeviceAddress10};
use hardware_registers::register_address::{RegisterAddress8, RegisterAddress16};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let [hi, lo, ..] = *data else { return };
    let value = u16::from_be_bytes([hi, lo]);

    let register = RegisterAddress16::new(value);
    assert_eq!(register.into_inner(), value);
    assert_eq!(
        RegisterAddress8::try_from(register).is_ok(),
        u8::try_from(value).is_ok()
    );

    let device = DeviceAddress10::new(value);
    assert!(device.into_inner() < 1024);
    assert_eq!(
        DeviceAddress7::try_from(device).is_ok(),
        device.into_inner() < 128
    );
});
