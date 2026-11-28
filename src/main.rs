#![no_std]
#![no_main]

use core::cell::Cell;
use core::time::Duration;

extern crate alloc;

use alloc::boxed::Box;
use defmt::*;
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_rp::gpio::{Level, Output};
use embassy_rp::peripherals::UART1;
use embassy_rp::uart::{BufferedInterruptHandler, BufferedUart};
use embassy_rp::{bind_interrupts, uart};
use embassy_sync::blocking_mutex::CriticalSectionMutex;
use embassy_time::{Instant, Timer};
use embedded_alloc::LlffHeap as Heap;
use libosdp::{Channel, ChannelError, Command, PdInfoBuilder, Platform, Submission};
use panic_probe as _;
use static_cell::StaticCell;

// this will depend on the PD.
const BAUDRATE: i32 = 19_200;
// you can play around with the size, I've made a guess for the size.
const HEAP_SIZE: usize = 1024 * 4;

//
#[global_allocator]
static HEAP: Heap = Heap::empty();

bind_interrupts!(struct Irqs {
    UART1_IRQ => BufferedInterruptHandler<UART1>;
});

fn millis() -> u64 {
    Instant::now().as_millis()
}

static RNG_STATE: CriticalSectionMutex<Cell<u32>> =
    CriticalSectionMutex::new(Cell::new(0x2545_f491));

/// NOTE: This was lifted from the `no_std` example: https://github.com/osdp-dev/libosdp-rs/blob/3d5af0128bdde22b80cc1a2c2bd13c1ac2d5d242/libosdp/examples/no_std/src/main.rs#L63-L76
/// QEMU's MPS2 has no TRNG, so xorshift keeps the demo self-contained. Secure
/// channel challenges are drawn from this: a real product must read a
/// hardware TRNG here instead.
fn random() -> u32 {
    critical_section::with(|cs| {
        let state = RNG_STATE.borrow(cs);
        let mut x = state.get() ^ millis() as u32;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        state.set(x);
        x
    })
}

static PLATFORM: Platform = Platform { millis, random };

/// NOTE: This was lifted from the `no_std` example: https://github.com/osdp-dev/libosdp-rs/blob/3d5af0128bdde22b80cc1a2c2bd13c1ac2d5d242/libosdp/examples/no_std/src/main.rs#L63-L76
/// newlib-nano's snprintf() shares its output code with asprintf(), which
/// grows a buffer it allocated itself, so the link wants malloc() and the
/// _sbrk() under it even though LibOSDP's fixed buffers never get there.
/// Refusing every request keeps a second heap from ever growing.
#[unsafe(no_mangle)]
extern "C" fn _sbrk(_increment: isize) -> *mut core::ffi::c_void {
    usize::MAX as *mut core::ffi::c_void
}

struct OSDPChannel<'a> {
    uart: BufferedUart<'a>,
}

impl<'a> OSDPChannel<'a> {
    fn new(uart: BufferedUart<'a>) -> Self {
        Self { uart }
    }
}

impl Channel for OSDPChannel<'_> {
    fn read(&mut self, buf: &mut [u8]) -> Result<usize, ChannelError> {
        let mut n = 0;
        if self.uart.read_ready()? {
            self.uart.blocking_read(buf)?;
            n = buf.len();
        }
        Ok(n)
    }

    fn write(&mut self, buf: &[u8]) -> Result<(), ChannelError> {
        let x = self.uart.blocking_write(buf);
        if x.is_err() {
            error!("error flushing uart {}", x)
        }
        Ok(())
    }

    fn flush(&mut self) {
        let x = self.uart.blocking_flush();
        if x.is_err() {
            error!("error flushing uart {}", x)
        }
    }
}

// #[rustfmt::skip]
// const SC_KEY: [u8; 16] = [
//     0x94, 0x4b, 0x8e, 0xdd, 0xcb, 0xaa, 0x2b, 0x5f,
//     0xe2, 0xb0, 0x14, 0x8d, 0x1b, 0x2f, 0x95, 0xc9,
// ];

fn pd_info() -> PdInfoBuilder {
    PdInfoBuilder::new()
        .name("PD 0")
        .unwrap()
        .address(0)
        .unwrap()
        .baud_rate(BAUDRATE)
        .unwrap()
    // .flag(Flag::EnforceSecure)
    // .secure_channel_key(SC_KEY)
}

#[embassy_executor::main(
    executor = "embassy_rp::executor::Executor",
    entry = "cortex_m_rt::entry"
)]

async fn main(_spawner: Spawner) {
    unsafe {
        embedded_alloc::init!(HEAP, HEAP_SIZE);
    }
    let p = embassy_rp::init(Default::default());
    let _led = Output::new(p.PIN_17, Level::Low);

    libosdp::set_platform(&PLATFORM);

    let osdp_chan = {
        const BUF_SIZE: usize = 256;
        let mut config = uart::Config::default();
        config.baudrate = BAUDRATE as u32;
        static TX_BUF: StaticCell<[u8; BUF_SIZE]> = StaticCell::new();
        static RX_BUF: StaticCell<[u8; BUF_SIZE]> = StaticCell::new();
        let tx_buf = &mut TX_BUF.init([0; BUF_SIZE])[..];
        let rx_buf = &mut RX_BUF.init([0; BUF_SIZE])[..];
        let uart = uart::BufferedUart::new(p.UART1, p.PIN_4, p.PIN_5, Irqs, tx_buf, rx_buf, config);
        Box::new(OSDPChannel::new(uart))
    };

    const CMD: Command = Command::Buzzer(libosdp::BuzzerCommand {
        reader: 0,
        action: libosdp::Buzzer::Tone {
            on: Duration::from_millis(100),
            off: Duration::from_millis(100),
            repeat: 2,
        },
    });
    let pd_0 = pd_info();
    let mut builder = libosdp::ControlPanelBuilder::new(osdp_chan);

    builder.add_pd(pd_0).unwrap();
    let cp = builder.build().unwrap();

    let mut command: Option<Submission> = None;
    loop {
        cp.refresh();
        while let Some((pd, event)) = cp.next_event() {
            info!("PD {}: {:?}", pd, event);
            command = match cp.submit(pd, CMD) {
                Ok(sub) => Some(sub),
                Err(e) => {
                    error!("command error: {}", e);
                    None
                }
            }
        }
        if let Some(c) = &command {
            if c.status() != Some(Ok(())) {
                error!("command not completed")
            } else {
                info!("command completed");
            }
        }

        Timer::after_millis(50).await;
    }
}
