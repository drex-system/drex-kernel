// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
#![no_std]
#![no_main]

mod serial;

use core::fmt::Write;
use core::panic::PanicInfo;
use limine::{BaseRevision, RequestsEndMarker, RequestsStartMarker, request::{HhdmRequest, MemmapRequest}};
use x86_64::VirtAddr;

#[used]
#[unsafe(link_section = ".limine_requests_start_marker")]
static REQUESTS_START: RequestsStartMarker = RequestsStartMarker::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static BASE_REVISION: BaseRevision = BaseRevision::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static MEM_MAP_REQUEST: MemmapRequest = MemmapRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests")]
static HHDM_REQUEST: HhdmRequest = HhdmRequest::new();

#[used]
#[unsafe(link_section = ".limine_requests_end_marker")]
static REQUESTS_END: RequestsEndMarker = RequestsEndMarker::new();

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    let mut com1 = serial::Serial::new(serial::Serial::COM1);
    com1.init();
    let _ = write!(com1, "Start _start()\n");

    assert!(BASE_REVISION.is_supported());

    let _ = write!(com1, "Hello, Drex\n");

    if let Some(resp) = MEM_MAP_REQUEST.response() {
        for entry in resp.entries().iter() {
            let ty = match entry.type_ {
                0 => "usable",
                1 => "reserved",
                2 => "acpi_reclaimable",
                3 => "acpi_nvs",
                4 => "bad",
                5 => "bootloader",
                6 => "kernel",
                7 => "framebuffer",
                _ => "other",
            };
            let _ = write!(com1, "base={:#x} len={:#x} type={}\n", entry.base, entry.length, ty);
        }

        let _ = write!(com1, "entries: {}\n", resp.entries().len());
    }

    let hhdm_offset = HHDM_REQUEST.response()
        .expect("HHDM_REQUEST.response() returned None")
        .offset;

    let _ = write!(com1, "hhdm_offset = {:#x}\n", hhdm_offset);
    const PHYS_TEST: u64 = 0x100000;

    let virt = VirtAddr::new(hhdm_offset) + PHYS_TEST;
    let _ = write!(com1, "Read 0x100000: {}\n", unsafe { *virt.as_ptr::<u64>() });

    loop {
        unsafe { core::arch::asm!("hlt") }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    let mut com1 = serial::Serial::new(serial::Serial::COM1);
    let _ = write!(com1, "PANIC: {}\n", info);
    loop {
        unsafe { core::arch::asm!("hlt") }
    }
}
