
use core::panic::PanicInfo;

#[panic_handler]
fn panic(panic_info: &PanicInfo) -> ! {
    if let Some(location) = panic_info.location() {
        println!(
            "Panicked at {}:{} {}",
            location.file(),
            location.line(),
            // 2. 使用 and_then 展开 Option，解决 E0599
            panic_info.message().and_then(|m| m.as_str()).unwrap_or("(no message)")
        );
    } else {
        println!("Panicked: {}", panic_info.message().and_then(|m| m.as_str()).unwrap_or("(no message)"));
    }
    loop {}
}