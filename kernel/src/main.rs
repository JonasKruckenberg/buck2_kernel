#![no_std]
#![no_main]

#[unsafe(no_mangle)]
extern "C" fn _start() {
    // println!("hello world")
}

#[panic_handler]
fn panic_handler(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {}
}
