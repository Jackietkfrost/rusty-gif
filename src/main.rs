#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod capture;
mod export;
mod frame;
mod win32;

fn main() {
    if let Err(error) = app::run() {
        let text = win32::wide(&error);
        let caption = win32::wide("Rusty GIF");
        unsafe {
            win32::MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                caption.as_ptr(),
                win32::MB_ICONERROR,
            );
        }
    }
}
