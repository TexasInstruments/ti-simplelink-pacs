#![no_std]
#![no_main]

use cc274x_cc276x_pac as cc274x_cc276x;
use cc274x_cc276x_pac::ccfg::Ccfg;
use cc274x_cc276x_pac::scfg::Scfg;
use cortex_m_rt::entry;

// pick a panicking behavior
use panic_halt as _; // you can put a breakpoint on `rust_begin_unwind` to catch panics
                     // use panic_abort as _; // requires nightly
                     // use panic_itm as _; // logs messages over ITM; requires ITM support
                     // use panic_semihosting as _; // logs messages to the host stderr; requires a debugger
use rtt_target::rtt_init_defmt;

// CCFG configuration - Customer Configuration
#[used]
#[no_mangle]
#[link_section = ".ccfg"]
pub static CCFG: Ccfg = Ccfg::new().update_crcs();

// SCFG configuration - Security Configuration (specific to cc274x_cc276x)
#[used]
#[no_mangle]
#[link_section = ".scfg"]
pub static SCFG: Scfg = Scfg::new().update_crcs();

#[entry]
fn main() -> ! {
    rtt_init_defmt!();
    defmt::println!("Init CC274x_CC276x");
    let p = cc274x_cc276x::Peripherals::take().unwrap();
    // VDDIO pad power is off at reset; the SDK GPIO_init() enables it and the GPIO clock
    p.clkctl.clkenset0().write(|w| w.gpio().set_bit());
    p.pmctl.aonrset1().write(|w| w.vddiopgio().set_bit());
    p.gpio.doe19_16().write(|w| w.dio16().set_bit());

    loop {
        p.gpio.douttgl19_16().write(|w| w.dio16().set_bit());
        cortex_m::asm::delay(48_000_000);
        defmt::println!("Hello from CC274x_CC276x!");
    }
}
