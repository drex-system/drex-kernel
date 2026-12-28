#![no_std]
#![no_main]

mod serial;

use core::panic::PanicInfo;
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

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let com1 = serial::Serial::new(serial::Serial::COM1);
    com1.init();
    com1.print("Start _start()\n");
    assert!(BASE_REVISION.is_supported());
    let text: &str = "Hello, Drex\n";

    com1.print(text);

    panic!("some text");

    loop {
        unsafe { core::arch::asm!("hlt") }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    use core::fmt::Write;

    let mut com1 = serial::Serial::new(serial::Serial::COM1);
    let _ = write!(com1, "PANIC: {}\n", info);
    loop {
        unsafe { core::arch::asm!("hlt") }
    }
}
