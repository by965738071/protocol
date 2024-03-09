use std::ffi::{c_char, CString};

static mut CALLBACK: Option<extern "C" fn(*const c_char) -> ()> = None;


#[no_mangle]
#[inline]
pub extern "C" fn register_callback(callback: extern "C" fn(*const c_char) -> ()) {
 
        unsafe { CALLBACK = Some(callback) };
   
}

// 模拟有新数据时调用回调函数
pub fn simulate_new_data() {
    let data = CString::new("Hello from Rust").expect("Failed to create CString");
 
        if let Some(callback) = unsafe { CALLBACK } {
            callback(data.as_ptr());
     
    }
}


#[no_mangle]
#[inline]
pub extern "C" fn info() -> (*const *const c_char, usize) {
    let strings = vec!["Hello".to_string(), "World".to_string()];
    let c_strings: Vec<_> = strings
        .iter()
        .map(|s| CString::new(s.as_str()).unwrap())
        .collect();
    let raw_pointers: Vec<_> = c_strings.iter().map(|s| s.as_ptr()).collect();
    let ptr = raw_pointers.as_ptr();
    std::mem::forget(c_strings); // 防止 c_strings 被释放
    (ptr, strings.len())
}
