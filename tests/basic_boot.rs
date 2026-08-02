#![no_std]
#![no_main]
#![feature(custom_test_frameworks)]
#![test_runner(net_os::test_run)]
#![reexport_test_harness_main = "t_main"]

use core::panic::PanicInfo;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    //------
    t_main();
    //------
    loop {}
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    net_os::test_panic_handler(info);
}
