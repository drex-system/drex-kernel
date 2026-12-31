// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.
use core::fmt;
use x86_64::instructions::port::{PortReadOnly, PortWriteOnly};

#[derive(Clone, Copy)]
pub struct Serial {
    port: u16,
}

impl Serial {
    pub const COM1: u16 = 0x3F8;

    pub fn new(port: u16) -> Self {
        Self { port }
    }

    pub fn init(&self) {
        unsafe {
            PortWriteOnly::<u8>::new(self.port + 1).write(0x00); // выключить прерывания
            PortWriteOnly::<u8>::new(self.port + 3).write(0x80); // включить DLAB
            PortWriteOnly::<u8>::new(self.port + 0).write(0x01); // скорость, младший байт
            PortWriteOnly::<u8>::new(self.port + 1).write(0x00); // скорость, старший байт
            PortWriteOnly::<u8>::new(self.port + 3).write(0x03); // выключить DLAB, формат 8N1
            PortWriteOnly::<u8>::new(self.port + 2).write(0xC7); // включить FIFO
            PortWriteOnly::<u8>::new(self.port + 4).write(0x0B); // включить RTS/DSR
        }
    }

    pub fn write_bytes(self, byte: u8) {
        let mut lsr = PortReadOnly::<u8>::new(self.port + 5);
        while (unsafe { lsr.read() } & 0x20) == 0 {}

        unsafe { PortWriteOnly::<u8>::new(self.port).write(byte) }
    }

    pub fn print(&self, s: &str) {
        for b in s.bytes() {
            self.write_bytes(b);
        }
    }
}

impl fmt::Write for Serial {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.print(s);
        Ok(())
    }
}
