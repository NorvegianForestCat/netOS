#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(net_os::test_run)]
#![reexport_test_harness_main = "t_main"]

use core::panic::PanicInfo;

use net_os::{print, vga::WRITER};

//----------------------------------

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    net_os::init();

    #[cfg(test)]
    t_main();
    print!("hi");

    loop {}
}

//----------------------------------

//---------------------------------

#[cfg(not(test))]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    net_os::eprintln!("ERROR: {info}");

    //------
    loop {}
}

#[cfg(test)]
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    net_os::test_panic_handler(info)
}
