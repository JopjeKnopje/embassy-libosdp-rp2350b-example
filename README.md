# Vloedstuk

Launchpad door controller

## Running

Upload using probe-rs with a specific log level [see](https://defmt.ferrous-systems.com/filtering).

```bash

DEFMT_LOG="debug" cargo run
```

## Setup

This project is templated from: https://github.com/lulf/embassy-template.git

Install the rust toolchain using [rustup](https://rustup.rs/)

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

cargo-binstall from [here](https://github.com/cargo-bins/cargo-binstall#linux-and-macos)

```bash
curl -L --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash
```

install [prek](https://github.com/j178/prek#installation) using any of its installtion methods.

```bash
# install prek locally into the repo
prek install
```

probe-rs from [here](https://probe.rs/docs/getting-started/installation/) using binstall

```bash
cargo binstall probe-rs-tools
```

```bash
# add the RP2350B core as a target for rust to compile to
rustup target add  thumbv8m.main-none-eabihf
```

### Upload with RPI debugprobe

You can use a spare RPI as a "debugprobe", to do this download the [debugprobe](https://github.com/raspberrypi/debugprobe/releases) firmware. And connect to the Target PI with the pinout mentioned below.

Download and install the [udev rules](https://probe.rs/docs/getting-started/probe-setup/), I've also added my user to the `plugdev` group. although I'm not sure if that was necessary.

```txt
# SWD
RPI-debugprobe GND -> Pico B GND
RPI-debugprobe GP2 -> Pico B SWCLK
RPI-debugprobe GP3 -> Pico B SWDIO
# UART forwarding
RPI-debugprobe GP4/UART1 TX -> Pico B GP1/UART0 RX
RPI-debugprobe GP5/UART1 RX -> Pico B GP0/UART0 TX
```

more docx in the [getting-started](https://pip-assets.raspberrypi.com/categories/609-microcontroller-boards/documents/RP-008276-DS-4-getting-started-with-pico.pdf) guide.

### Serial

I use [tio](https://github.com/tio/tio) to connect over serial.

```bash
# see what port
tio --list

tio <PORT>

```

## Pinout

![pinout](https://www.waveshare.com/w/upload/f/fd/700px-RP2350-ETH-8DI-8RO-details-inter.jpg)

## Fixes

- https://embassy.dev/book/#_error_only_one_package_in_the_dependency_graph_may_specify_the_same_links_value

## Resources

- [rp-hal](https://github.com/rp-rs/rp-hal)
- https://pico.implrust.com/cargo-generate.html
- https://www.waveshare.com/rp2350-eth-8di-8ro.htm
- https://www.waveshare.com/wiki/RP2350-ETH-8DI-8RO
- [RP2350 - datasheet](https://pip-assets.raspberrypi.com/categories/1214-rp2350/documents/RP-008373-DS-3-rp2350-datasheet.pdf)
- https://pico.implrust.com/rfid/mifare.html
- https://www.usb.org/defined-class-codes

## Q&A

- [DMA vs IRQ](https://electronics.stackexchange.com/questions/340310/why-not-always-use-dma-in-favor-of-interrupts-with-uart-on-stm32)

## Hardware docx

- [RS485 IC](https://www.mouser.com/datasheet/2/146/SP3485_100_061912-4499.pdf)
