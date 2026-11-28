# embassy-libosdp-rp2350b-example

This project is templated from: [lulf/embassy-template](https://github.com/lulf/embassy-template.git) with the [libOSDP](https://github.com/osdp-dev/libosdp-rs) [no_std](https://github.com/osdp-dev/libosdp-rs/blob/master/libosdp/examples/no_std/src/main.rs) example mixed in. It was originally made to run on a [RP2350-ETH-8DI-8RO](https://www.waveshare.com/wiki/RP2350-ETH-8DI-8RO) board. But since embassy is pretty modular you can run it on most boards I reckon.

It implements a [CP](https://doc.osdp.dev/api/control-panel) which listens for OSDP events `UART1`. When an event occurs it sends out a command which triggers the buzzer. I'm using the [Hikvision DS-K1108AM](https://www.credexalarmsystems.eu/nl/hikvision-ds-k1108m-kaartlezer.html) as the keycard reader.

## Toolchain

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

## Upload with RPI debugprobe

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
