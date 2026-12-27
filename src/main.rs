#![no_std]
#![no_main]

use core::panic::PanicInfo;
use limine::BaseRevision;
use x86_64::instructions::port::{PortReadOnly, PortWriteOnly};

#[used]
#[unsafe(link_section = ".limine_requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();

const COM1: u16 = 0x3F8;

unsafe fn write_bytes(port: u16, byte: u8) {
    let mut lsr = PortReadOnly::<u8>::new(COM1 + 5);
    while ( unsafe { lsr.read() } & 0x20) == 0 {}

    unsafe { PortWriteOnly::<u8>::new(port).write(byte) }
}

fn print(s: &str) {
    for b in s.bytes() {
        unsafe { write_bytes(COM1, b) };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    assert!(BASE_REVISION.is_supported());
    let text: &str = "Hello, Drex";

    print(text);

    loop {
        unsafe { core::arch::asm!("hlt") }
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        unsafe { core::arch::asm!("hlt") }
    }
}
