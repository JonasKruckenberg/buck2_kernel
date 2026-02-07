#![no_std]
#![no_main]

// placeholder no_std binary

#[unsafe(no_mangle)]
extern "C" fn _start() {
    // println!("hello world")
}

#[panic_handler]
fn panic_handler(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {}
}
