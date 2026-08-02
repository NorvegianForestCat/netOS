//lib

#![no_std]
#![feature(custom_test_frameworks)]
#![test_runner(test_run)]
#![reexport_test_harness_main = "t_main"]
#![cfg_attr(test, no_main)]
#![feature(abi_x86_interrupt)]

use core::panic::PanicInfo;

pub mod gdt;
pub mod interrupts;
pub mod serial;
pub mod vga;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum QemuExitCode {
    Success = 0x10,
    Failed = 0x11,
}

#[cfg(test)]
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    init();
    t_main();

    loop {}
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    test_panic_handler(info)
}

pub fn init() {
    gdt::init();
    interrupts::idt_init();
}

pub trait Testable {
    fn exec(&self) -> ();
}

impl<T> Testable for T
where
    T: Fn(),
{
    fn exec(&self) -> () {
        serial_print!("{}>>>\t", core::any::type_name::<T>());
        self();
        serial_println!("[OK]");
    }
}

pub fn test_run(tests: &[&dyn Testable]) {
    serial_println!("Tests started: {} in total", tests.len());

    for &test in tests {
        test.exec();
    }

    exit_qemu(QemuExitCode::Success);
}

pub fn test_panic_handler(info: &PanicInfo) -> ! {
    serial_println!("Error: {info}");
    exit_qemu(QemuExitCode::Failed);

    loop {}
}

pub fn exit_qemu(exit_code: QemuExitCode) {
    use x86_64::instructions::port::Port;

    unsafe {
        let mut port: Port<u32> = Port::new(0xf4);

        port.write(exit_code as u32);
    };
}
