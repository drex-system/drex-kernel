#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[unsafe(no_mangle)]
static mut STACK: [u8; 4096] = [0; 4096];

core::arch::global_asm!(
    ".global _start",
    "_start:",
    "lea rsp, [rip + STACK + 4096]",
    "call rust_main",
    ".Lhalt:",
    "hlt",
    "jump .Lhalt",
);

#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> ! {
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
