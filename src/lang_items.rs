use core::panic::PanicInfo;



// 标记core库中的panic!宏要对接的函数
// 通过panicinfo获取错误信息
#[panic_handler]
fn panic(info: &PanicInfo) -> !{
    loop {
        
    }
}