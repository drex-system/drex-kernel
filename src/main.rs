#![no_std]
#![no_main]

use core::panic::PanicInfo;
use x86_64::instructions::port::{PortReadOnly, PortWriteOnly};
use limine::{BaseRevision, RequestsEndMarker, RequestsStartMarker};

#[used]
#[unsafe(link_section = ".limine_requests_start_marker")]
static REQUESTS_START: RequestsStartMarker = RequestsStartMarker::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();

#[used]
#[unsafe(link_section = ".limine_requests_end_marker")]
static REQUESTS_END: RequestsEndMarker = RequestsEndMarker::new();

const COM1: u16 = 0x3F8;

fn write_bytes(port: u16, byte: u8) {
    let mut lsr = PortReadOnly::<u8>::new(port + 5);
    while ( unsafe { lsr.read() } & 0x20) == 0 {}

    unsafe { PortWriteOnly::<u8>::new(port).write(byte) }
}

fn init_serial(port: u16) {
    unsafe {
        PortWriteOnly::<u8>::new(port + 1).write(0x00); // выключить прерывания
        PortWriteOnly::<u8>::new(port + 3).write(0x80); // включить DLAB
        PortWriteOnly::<u8>::new(port + 0).write(0x01); // скорость, младший байт
        PortWriteOnly::<u8>::new(port + 1).write(0x00); // скорость, старший байт
        PortWriteOnly::<u8>::new(port + 3).write(0x03); // выключить DLAB, формат 8N1
        PortWriteOnly::<u8>::new(port + 2).write(0xC7); // включить FIFO
        PortWriteOnly::<u8>::new(port + 4).write(0x0B); // включить RTS/DSR
    }
}

fn print(port: u16, s: &str) {
    for b in s.bytes() {
        write_bytes(port, b);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    init_serial(COM1);
    print(COM1, "Start _start()\n");
    assert!(BASE_REVISION.is_supported());
    let text: &str = "Hello, Drex\n";

    print(COM1, text);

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
