extern crate winapi;

use std::char;
use std::ptr::null_mut;
use winapi::shared::minwindef::{LPARAM, LRESULT, WPARAM};
use winapi::um::winuser::{
    GetAsyncKeyState, GetKeyNameTextW, MapVirtualKeyW, SetWindowsHookExA, ToUnicode,
    UnhookWindowsHookEx, HC_ACTION, KBDLLHOOKSTRUCT, WH_KEYBOARD_LL,
};

const WM_KEYDOWN: WPARAM = 0x0100; // 将 WM_KEYDOWN 显式声明为 WPARAM 类型

unsafe extern "system" fn hook_proc(n_code: i32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    if n_code == HC_ACTION && w_param == WM_KEYDOWN {
        let kb_hook = l_param as *const KBDLLHOOKSTRUCT;
        let vk_code = (*kb_hook).vkCode;
        let scan_code = (*kb_hook).scanCode;
        let mut key_state: [u8; 256] = [0; 256];
        let mut unicode_buff: [u16; 2] = [0; 2];
        if ToUnicode(
            vk_code,
            scan_code,
            key_state.as_mut_ptr(),
            unicode_buff.as_mut_ptr(),
            2,
            0,
        ) > 0
        {
            let unicode = unicode_buff[0] as u32;
            if unicode < 0x10000 {
                let ch = char::from_u32(unicode).unwrap();
                println!("Key pressed: {} -> {}", ch, get_key_name(vk_code));
            }
        }
    }
    // 必须调用 CallNextHookEx，否则可能导致键盘无法正常工作
    winapi::um::winuser::CallNextHookEx(null_mut(), n_code, w_param, l_param)
}
/*
fn get_key_name(vk_code: u32) -> String {


    let mut key_name = [0u16; 16];
    let scan_code = unsafe { MapVirtualKeyW(vk_code, 0) };
    let result = unsafe {
        GetKeyNameTextW(
            (((scan_code << 16) | 1) as LPARAM).try_into().unwrap(),
            key_name.as_mut_ptr(),
            16,
        )
    };
    if result > 0 {


            let shift_pressed = (unsafe { GetAsyncKeyState(winapi::um::winuser::VK_SHIFT) }) != 0;
            println!("{shift_pressed}");
            let caps_lock_on = (unsafe { GetAsyncKeyState(winapi::um::winuser::VK_CAPITAL) }) != 0;
            println!("{caps_lock_on}");
            let ctrl_pressed = (unsafe { GetAsyncKeyState(winapi::um::winuser::VK_CONTROL) }) != 0;
            println!("{ctrl_pressed                     }");


        let mut key_name_str = String::from_utf16_lossy(&key_name[..result as usize]);
        if shift_pressed ^ caps_lock_on {
            key_name_str.make_ascii_uppercase();
        } else {
            key_name_str.make_ascii_lowercase();
        }
        return key_name_str;
    }
    match char::from_u32(vk_code) {
        Some(ch) => {
            if shift_pressed ^ caps_lock_on {
                ch.to_uppercase().to_string()
            } else {
                ch.to_lowercase().to_string()
            }
        }
        None => format!("VK_{:X}", vk_code),
    }
} */

fn get_key_name(vk_code: u32) -> String {
    let mut key_name = [0u16; 16];
    let scan_code = unsafe { MapVirtualKeyW(vk_code, 0) };
    let result = unsafe {
        GetKeyNameTextW(
            ((scan_code << 16) | 1).try_into().unwrap(),
            key_name.as_mut_ptr(),
            16,
        )
    };
    if result > 0 {
        let key_name_str = String::from_utf16_lossy(&key_name[..result as usize]);
        key_name_str
    } else {
        match char::from_u32(vk_code) {
            Some(ch) => ch.to_string().to_lowercase(),
            None => format!("vk_{:X}", vk_code),
        }
    }
}

fn main() {
    unsafe {
        let hook = SetWindowsHookExA(WH_KEYBOARD_LL, Some(hook_proc), null_mut(), 0);
        if hook.is_null() {
            panic!("Failed to install hook");
        }

        // 进入消息循环
        loop {
            // 等待消息
            let mut msg = std::mem::zeroed();
            if winapi::um::winuser::GetMessageA(&mut msg, null_mut(), 0, 0) > 0 {
                winapi::um::winuser::TranslateMessage(&msg);
                winapi::um::winuser::DispatchMessageA(&msg);
            }
        }

        // 程序结束时，移除钩子
        UnhookWindowsHookEx(hook);
    }
}
