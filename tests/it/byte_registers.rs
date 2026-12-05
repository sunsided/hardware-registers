//! Bus-agnostic registers that are not small bit fields, modelled after a bench power
//! supply addressed by 8-bit register ids over a framed serial link (issue #7):
//! `f32` values, a block of several values, a bulk block and variable-length ASCII.

use hardware_registers::register_address::RegisterAddress8;
use hardware_registers::sizes::{Bytes, R4};
use hardware_registers::{
    ByteOrder, FromBits, HardwareRegister, ReadableRegister, Register, ToBits, TryFromBits,
    WritableHardwareRegister, WritableRegister,
};

/// Voltage setpoint, an IEEE-754 `f32` in little endian.
#[derive(Copy, Clone, Debug, PartialEq)]
struct VoltageSetpoint(f32);

impl HardwareRegister<R4> for VoltageSetpoint {
    const BYTE_ORDER: ByteOrder = ByteOrder::LittleEndian;
}
impl WritableHardwareRegister<R4> for VoltageSetpoint {}

impl Register<RegisterAddress8, R4> for VoltageSetpoint {
    const REGISTER_ADDRESS: RegisterAddress8 = RegisterAddress8::new(0xC1);
    type Backing = [u8; 4];
}

impl FromBits<[u8; 4]> for VoltageSetpoint {
    fn from_bits_ref(value: &[u8; 4]) -> Self {
        Self(f32::from_le_bytes(*value))
    }
}

impl ToBits for VoltageSetpoint {
    type Target = [u8; 4];

    fn to_bits(&self) -> [u8; 4] {
        self.0.to_le_bytes()
    }
}

/// Measured voltage, current and power: three `f32` in 12 bytes.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Measurements {
    voltage: f32,
    current: f32,
    power: f32,
}

/// Reads the little-endian `f32` at `offset`.
fn f32_at(bytes: &[u8], offset: usize) -> f32 {
    let mut b = [0; 4];
    b.copy_from_slice(
        bytes
            .get(offset..offset.saturating_add(4))
            .expect("offset is in range"),
    );
    f32::from_le_bytes(b)
}

impl HardwareRegister<Bytes<12>> for Measurements {
    const BYTE_ORDER: ByteOrder = ByteOrder::LittleEndian;
}

impl Register<RegisterAddress8, Bytes<12>> for Measurements {
    const REGISTER_ADDRESS: RegisterAddress8 = RegisterAddress8::new(0xC3);
    type Backing = [u8; 12];
}

impl FromBits<[u8; 12]> for Measurements {
    fn from_bits_ref(value: &[u8; 12]) -> Self {
        Self {
            voltage: f32_at(value, 0),
            current: f32_at(value, 4),
            power: f32_at(value, 8),
        }
    }
}

/// The bulk register returning all others in one 139-byte block; only two fields decoded.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Snapshot {
    input_voltage: f32,
    last: u8,
}

impl HardwareRegister<Bytes<139>> for Snapshot {
    const BYTE_ORDER: ByteOrder = ByteOrder::LittleEndian;
}

impl Register<RegisterAddress8, Bytes<139>> for Snapshot {
    const REGISTER_ADDRESS: RegisterAddress8 = RegisterAddress8::new(0xFF);
    type Backing = [u8; 139];
}

impl FromBits<[u8; 139]> for Snapshot {
    fn from_bits_ref(value: &[u8; 139]) -> Self {
        Self {
            input_voltage: f32_at(value, 0),
            last: value[138],
        }
    }
}

/// A variable-length ASCII register; the length comes from the transport frame.
#[derive(Debug, PartialEq)]
struct FirmwareVersion {
    buf: [u8; 16],
    len: usize,
}

impl FirmwareVersion {
    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.buf[..self.len]).unwrap_or_default()
    }
}

/// The payload is longer than [`FirmwareVersion`] can hold.
#[derive(Debug, PartialEq)]
struct TooLong(usize);

impl TryFromBits<[u8]> for FirmwareVersion {
    type Error = TooLong;

    fn try_from_bits_ref(value: &[u8]) -> Result<Self, Self::Error> {
        let mut buf = [0; 16];
        buf.get_mut(..value.len())
            .ok_or(TooLong(value.len()))?
            .copy_from_slice(value);
        Ok(Self {
            buf,
            len: value.len(),
        })
    }
}

/// Generic driver code over the bus-agnostic traits, as a serial transport would use them.
fn read<R, const N: usize>(payload: [u8; N]) -> Result<R, <R as TryFromBits<[u8; N]>>::Error>
where
    R: ReadableRegister<RegisterAddress8, Bytes<N>>
        + Register<RegisterAddress8, Bytes<N>, Backing = [u8; N]>
        + TryFromBits<[u8; N]>,
{
    R::try_from_bits(payload)
}

/// Encodes a write frame body: register id followed by the payload.
fn write<R, Size>(reg: &R) -> (u8, R::Backing)
where
    Size: hardware_registers::sizes::RegisterSizeInformation,
    R: WritableRegister<RegisterAddress8, Size>,
{
    (R::REGISTER_ADDRESS.into_inner(), reg.to_bits())
}

/// Write-only command register: no decoder.
struct ClearProtection;

impl HardwareRegister<Bytes<1>> for ClearProtection {}
impl WritableHardwareRegister<Bytes<1>> for ClearProtection {}

impl Register<RegisterAddress8, Bytes<1>> for ClearProtection {
    const REGISTER_ADDRESS: RegisterAddress8 = RegisterAddress8::new(0xDB);
    type Backing = [u8; 1];
}

impl ToBits for ClearProtection {
    type Target = [u8; 1];

    fn to_bits(&self) -> [u8; 1] {
        [1]
    }
}

#[test]
fn write_only_register() {
    assert_eq!(write(&ClearProtection), (0xDB, [1]));
}

#[test]
fn f32_round_trip() {
    let (id, bytes) = write(&VoltageSetpoint(12.5));
    assert_eq!(id, 0xC1);
    assert_eq!(bytes, 12.5_f32.to_le_bytes());
    assert_eq!(VoltageSetpoint::from_bits(bytes), VoltageSetpoint(12.5));
    assert_eq!(VoltageSetpoint::SIZE_BYTES, 4);
}

#[test]
fn multi_value_block() {
    let mut raw = [0; 12];
    raw[..4].copy_from_slice(&5.0_f32.to_le_bytes());
    raw[4..8].copy_from_slice(&0.5_f32.to_le_bytes());
    raw[8..].copy_from_slice(&2.5_f32.to_le_bytes());
    let m: Measurements = match read(raw) {
        Ok(m) => m,
        Err(e) => match e {},
    };
    assert_eq!(
        m,
        Measurements {
            voltage: 5.0,
            current: 0.5,
            power: 2.5
        }
    );
    assert_eq!(Measurements::SIZE_BYTES, 12);
}

#[test]
fn bulk_block() {
    let mut raw = [0; 139];
    raw[..4].copy_from_slice(&24.0_f32.to_le_bytes());
    raw[138] = 0x7F;
    let s = Snapshot::from_bits(raw);
    assert_eq!(
        s,
        Snapshot {
            input_voltage: 24.0,
            last: 0x7F
        }
    );
    assert_eq!(Snapshot::SIZE_BYTES, 139);
}

#[test]
fn variable_length_ascii() {
    let payload: &[u8] = b"V1.2.3";
    let v = FirmwareVersion::try_from_bits_ref(payload).map(|v| v.len);
    assert_eq!(v, Ok(6));
    let v = FirmwareVersion::try_from_bits_ref(b"V1.2.3".as_slice());
    assert_eq!(v.as_ref().map(FirmwareVersion::as_str), Ok("V1.2.3"));
    assert_eq!(
        FirmwareVersion::try_from_bits_ref([b'x'; 17].as_slice()),
        Err(TooLong(17))
    );
}
