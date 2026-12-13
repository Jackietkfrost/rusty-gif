#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "windows")]
mod app;
#[cfg(target_os = "linux")]
mod app_linux;
mod capture;
mod export;
mod frame;
#[cfg(target_os = "windows")]
mod win32;
#[cfg(target_os = "linux")]
mod x11;

fn main() {
    #[cfg(target_os = "windows")]
    {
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

    #[cfg(target_os = "linux")]
    {
        if let Err(error) = app_linux::run() {
            eprintln!("Rusty GIF: {error}");
            std::process::exit(1);
        }
    }
}
