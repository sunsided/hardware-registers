//! Support for SPI registers.

use crate::TryFromBits;
pub use crate::register_address::{RegisterAddress, RegisterAddress8, RegisterAddress16};
use crate::sizes::{R1, R2, RegisterSizeInformation};
pub use crate::{ReadableRegister, Register, WritableRegister};

/// An SPI register: a [`Register`] opted into SPI access.
///
/// The register address and backing type live in [`Register`]. Access is expressed by
/// [`ReadableSPIRegister`] and [`WritableSPIRegister`], which are implemented automatically
/// for registers implementing [`TryFromBits`] (or [`FromBits`](crate::FromBits))
/// and [`WritableHardwareRegister`](crate::WritableHardwareRegister) + [`ToBits`](crate::ToBits),
/// respectively.
pub trait SPIRegister<R, Size>: Register<R, Size>
where
    R: RegisterAddress,
    Size: RegisterSizeInformation,
{
}

/// A readable SPI register.
pub trait ReadableSPIRegister<R, Size>: SPIRegister<R, Size> + ReadableRegister<R, Size>
where
    R: RegisterAddress,
    Size: RegisterSizeInformation,
{
}

/// A writable SPI register.
pub trait WritableSPIRegister<R, Size>: SPIRegister<R, Size> + WritableRegister<R, Size>
where
    R: RegisterAddress,
    Size: RegisterSizeInformation,
{
}

/// Auto-implement [`ReadableSPIRegister`] for any decodable register.
impl<I, R, Size> ReadableSPIRegister<R, Size> for I
where
    I: SPIRegister<R, Size> + ReadableRegister<R, Size>,
    R: RegisterAddress,
    Size: RegisterSizeInformation,
{
}

/// Auto-implement [`WritableSPIRegister`] for any fitting writable register.
impl<I, R, Size> WritableSPIRegister<R, Size> for I
where
    I: SPIRegister<R, Size> + WritableRegister<R, Size>,
    R: RegisterAddress,
    Size: RegisterSizeInformation,
{
}

/// Marker trait for 8-bit SPI registers.
pub trait SPIRegister8:
    SPIRegister<RegisterAddress8, R1> + Register<RegisterAddress8, R1, Backing = u8> + Copy
{
}

/// Marker trait for readable 8-bit SPI registers.
///
/// Requires `TryFromBits<u8>` directly rather than via the generic readable trait:
/// the solver does not normalize `TryFromBits<Self::Backing>`, so generic code could
/// not name `<R as TryFromBits<u8>>::Error`. Every such register still implements it.
///
pub trait ReadableSPIRegister8: SPIRegister8 + TryFromBits<u8> {}

/// Marker trait for writable 8-bit SPI registers.
pub trait WritableSPIRegister8: SPIRegister8 + WritableSPIRegister<RegisterAddress8, R1> {}

/// Marker trait for 16-bit SPI registers.
pub trait SPIRegister16:
    SPIRegister<RegisterAddress16, R2> + Register<RegisterAddress16, R2, Backing = u16> + Copy
{
}

/// Marker trait for readable 16-bit SPI registers.
///
/// Requires `TryFromBits<u16>` directly rather than via the generic readable trait:
/// the solver does not normalize `TryFromBits<Self::Backing>`, so generic code could
/// not name `<R as TryFromBits<u16>>::Error`. Every such register still implements it.
pub trait ReadableSPIRegister16: SPIRegister16 + TryFromBits<u16> {}

/// Marker trait for writable 16-bit SPI registers.
pub trait WritableSPIRegister16:
    SPIRegister16 + WritableSPIRegister<RegisterAddress16, R2>
{
}

/// Auto-implement [`SPIRegister8`] for any fitting register.
impl<I> SPIRegister8 for I where
    I: SPIRegister<RegisterAddress8, R1> + Register<RegisterAddress8, R1, Backing = u8> + Copy
{
}

/// Auto-implement [`ReadableSPIRegister8`] for any fitting register.
impl<I> ReadableSPIRegister8 for I where I: SPIRegister8 + TryFromBits<u8> {}

/// Auto-implement [`WritableSPIRegister8`] for any fitting register.
impl<I> WritableSPIRegister8 for I where I: SPIRegister8 + WritableSPIRegister<RegisterAddress8, R1> {}

/// Auto-implement [`SPIRegister16`] for any fitting register.
impl<I> SPIRegister16 for I where
    I: SPIRegister<RegisterAddress16, R2> + Register<RegisterAddress16, R2, Backing = u16> + Copy
{
}

/// Auto-implement [`ReadableSPIRegister16`] for any fitting register.
impl<I> ReadableSPIRegister16 for I where I: SPIRegister16 + TryFromBits<u16> {}

/// Auto-implement [`WritableSPIRegister16`] for any fitting register.
impl<I> WritableSPIRegister16 for I where
    I: SPIRegister16 + WritableSPIRegister<RegisterAddress16, R2>
{
}
