# Hardware Register Traits

[![Crates.io][crates-image]][crates-link]
[![Docs][docs-image]][docs-link]
[![Build Status][build-image]][build-link]
[![Safety Dance][safety-image]][safety-link]
[![codecov][codecov-image]][codecov-link]
![MSRV][msrv-image]
[![EUPL 1.2 licensed][license-eupl-image]][license-eupl-link]
[![Apache 2.0 licensed][license-apache-image]][license-apache-link]
[![MIT licensed][license-mit-image]][license-mit-link]

Generic Rust hardware register support, including traits and types for processing
I2C devices, intended for use with
platform-agnostic drivers written using [embedded-hal].

## Requirements

- Rust 1.64+

## Used by

Register crates built on these traits, each paired with the driver that uses it:

| Device                                       | Registers                                     | Driver                         |
|----------------------------------------------|-----------------------------------------------|--------------------------------|
| ST LSM303DLHC accelerometer + compass        | [`lsm303dlhc-registers`][lsm303dlhc-registers] | [`lsm303dlhc-ng`][lsm303dlhc-ng] |
| ST L3GD20 gyroscope                          | [`l3gd20-registers`][l3gd20-registers]         | [`l3gd20-ng`][l3gd20-ng]         |
| ST LSM6DSV / LSM6DSV16X IMU                  | [`lsm6dsv-registers`][lsm6dsv-registers]       | [`lsm6dsv`][lsm6dsv]             |
| QST QMI8658A 6-axis IMU                      | [`qmi8658a-registers`][qmi8658a-registers]     | [`qmi8658a`][qmi8658a]           |
| Silan SC7A20 accelerometer                   | [`sc7a20-registers`][sc7a20-registers]         | [`sc7a20`][sc7a20]               |
| ST LIS2MDL magnetometer                      | [`lis2mdl-registers`][lis2mdl-registers]       | [`lis2mdl`][lis2mdl]             |
| QST QMC5883P magnetometer                    | [`qmc5883p-registers`][qmc5883p-registers]     | [`qmc5883p-ng`][qmc5883p-ng]     |
| Hynitron CST820 touch controller             | [`cst820-registers`][cst820-registers]         | [`cst820`][cst820]               |
| Chipone CO5300 AMOLED display controller     | [`co5300-registers`][co5300-registers]         | [`co5300`][co5300]               |
| Everest ES8311 audio codec                   | [`es8311-registers`][es8311-registers]         | [`es8311-ng`][es8311-ng]         |
| BM8563 real-time clock                       | [`bm8563-registers`][bm8563-registers]         | [`bm8563`][bm8563]               |
| TI TCA6408A 8-bit I²C I/O expander           | [`tca6408a-registers`][tca6408a-registers]     | [`tca6408a`][tca6408a]           |
| TI TCA9555 16-bit I²C I/O expander           | [`tca9555-registers`][tca9555-registers]       | [`tca9555-ng`][tca9555-ng]       |

See [all reverse dependencies on crates.io][reverse-deps] for the current list.

## Code of Conduct

We abide by the [Contributor Covenant][cc] and ask that you do as well.

## License

Copyright © 2024–2026 Markus Mayer

Triple licensed under your choice of either of:

- European Union Public Licence, Version 1.2, ([LICENSE-EUPL](https://github.com/sunsided/hardware-registers/blob/main/LICENSE-EUPL)
  or https://joinup.ec.europa.eu/collection/eupl/eupl-text-eupl-12)
- Apache License, Version 2.0, ([LICENSE-APACHE](https://github.com/sunsided/hardware-registers/blob/main/LICENSE-APACHE) or https://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](https://github.com/sunsided/hardware-registers/blob/main/LICENSE-MIT) or https://opensource.org/licenses/MIT)

[crates-image]: https://img.shields.io/crates/v/hardware-registers

[crates-link]: https://crates.io/crates/hardware-registers

[docs-image]: https://docs.rs/hardware-registers/badge.svg

[docs-link]: https://docs.rs/hardware-registers/

[build-image]: https://github.com/sunsided/hardware-registers/workflows/Rust/badge.svg

[build-link]: https://github.com/sunsided/hardware-registers/actions

[safety-image]: https://img.shields.io/badge/unsafe-forbidden-success.svg

[safety-link]: https://github.com/rust-secure-code/safety-dance/

[msrv-image]: https://img.shields.io/badge/rustc-1.64+-blue.svg

[license-eupl-image]: https://img.shields.io/badge/license-EUPL_1.2-blue.svg

[license-apache-image]: https://img.shields.io/badge/license-Apache_2.0-blue.svg

[license-mit-image]: https://img.shields.io/badge/license-MIT-blue.svg

[license-apache-link]: https://github.com/sunsided/hardware-registers/blob/develop/LICENSE-APACHE

[license-mit-link]: https://github.com/sunsided/hardware-registers/blob/develop/LICENSE-MIT

[license-eupl-link]: https://github.com/sunsided/hardware-registers/blob/develop/LICENSE-EUPL

[embedded-hal]: https://docs.rs/embedded-hal/

[codecov-image]: https://codecov.io/gh/sunsided/hardware-registers/graph/badge.svg?token=lYrBfZQ1nh

[codecov-link]: https://codecov.io/gh/sunsided/hardware-registers

[cc]: https://contributor-covenant.org

[reverse-deps]: https://crates.io/crates/hardware-registers/reverse_dependencies

[lsm303dlhc-registers]: https://crates.io/crates/lsm303dlhc-registers

[l3gd20-registers]: https://crates.io/crates/l3gd20-registers

[lsm6dsv-registers]: https://crates.io/crates/lsm6dsv-registers

[qmi8658a-registers]: https://crates.io/crates/qmi8658a-registers

[sc7a20-registers]: https://crates.io/crates/sc7a20-registers

[lis2mdl-registers]: https://crates.io/crates/lis2mdl-registers

[qmc5883p-registers]: https://crates.io/crates/qmc5883p-registers

[cst820-registers]: https://crates.io/crates/cst820-registers

[co5300-registers]: https://crates.io/crates/co5300-registers

[es8311-registers]: https://crates.io/crates/es8311-registers

[bm8563-registers]: https://crates.io/crates/bm8563-registers

[tca6408a-registers]: https://crates.io/crates/tca6408a-registers

[tca9555-registers]: https://crates.io/crates/tca9555-registers

[lsm303dlhc-ng]: https://crates.io/crates/lsm303dlhc-ng

[l3gd20-ng]: https://crates.io/crates/l3gd20-ng

[lsm6dsv]: https://crates.io/crates/lsm6dsv

[qmi8658a]: https://crates.io/crates/qmi8658a

[sc7a20]: https://crates.io/crates/sc7a20

[lis2mdl]: https://crates.io/crates/lis2mdl

[qmc5883p-ng]: https://crates.io/crates/qmc5883p-ng

[cst820]: https://crates.io/crates/cst820

[co5300]: https://crates.io/crates/co5300

[es8311-ng]: https://crates.io/crates/es8311-ng

[bm8563]: https://crates.io/crates/bm8563

[tca6408a]: https://crates.io/crates/tca6408a

[tca9555-ng]: https://crates.io/crates/tca9555-ng
