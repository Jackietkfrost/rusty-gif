use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use image::RgbaImage;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScreenRegion {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl ScreenRegion {
    pub fn is_valid(self) -> bool {
        self.width > 0 && self.height > 0
    }
}

#[derive(Debug)]
enum CaptureCommand {
    SetRegion(Option<ScreenRegion>),
    SetFps(u32),
    SetCursor(bool),
    Start,
    Stop,
    Grab,
    Shutdown,
}

#[derive(Debug)]
pub enum CaptureEvent {
    Frame { image: RgbaImage, delay_cs: u16 },
    Error(String),
}

pub struct CaptureService {
    commands: Sender<CaptureCommand>,
    events: Receiver<CaptureEvent>,
    join: Option<JoinHandle<()>>,
}

impl CaptureService {
    pub fn new() -> Self {
        let (command_tx, command_rx) = mpsc::channel();
        let (event_tx, event_rx) = mpsc::channel();
        let join = thread::Builder::new()
            .name("gifcam-capture".to_owned())
            .spawn(move || capture_worker(command_rx, event_tx))
            .ok();

        Self {
            commands: command_tx,
            events: event_rx,
            join,
        }
    }

    pub fn set_region(&self, region: Option<ScreenRegion>) {
        let _ = self.commands.send(CaptureCommand::SetRegion(region));
    }

    pub fn set_fps(&self, fps: u32) {
        let _ = self.commands.send(CaptureCommand::SetFps(fps.clamp(1, 60)));
    }

    pub fn set_cursor(&self, capture: bool) {
        let _ = self.commands.send(CaptureCommand::SetCursor(capture));
    }

    pub fn start(&self) {
        let _ = self.commands.send(CaptureCommand::Start);
    }

    pub fn stop(&self) {
        let _ = self.commands.send(CaptureCommand::Stop);
    }

    pub fn grab(&self) {
        let _ = self.commands.send(CaptureCommand::Grab);
    }

    pub fn try_recv(&self) -> Option<CaptureEvent> {
        self.events.try_recv().ok()
    }
}

impl Drop for CaptureService {
    fn drop(&mut self) {
        let _ = self.commands.send(CaptureCommand::Shutdown);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

fn capture_worker(commands: Receiver<CaptureCommand>, events: Sender<CaptureEvent>) {
    let mut interval = Duration::from_millis(100);
    let mut region: Option<ScreenRegion> = None;
    let mut capture_cursor = false;
    let mut recording = false;
    let mut last_capture = Instant::now();
    let mut last_sent: Option<Instant> = None;

    loop {
        while let Ok(command) = commands.try_recv() {
            match command {
                CaptureCommand::SetRegion(new_region) => {
                    region = new_region;
                    last_capture = Instant::now()
                        .checked_sub(interval)
                        .unwrap_or_else(Instant::now);
                    last_sent = None;
                }
                CaptureCommand::SetFps(fps) => {
                    interval = Duration::from_millis(1000 / fps.max(1) as u64);
                    last_capture = Instant::now()
                        .checked_sub(interval)
                        .unwrap_or_else(Instant::now);
                    last_sent = None;
                }
                CaptureCommand::SetCursor(capture) => {
                    capture_cursor = capture;
                }
                CaptureCommand::Start => {
                    recording = true;
                    last_capture = Instant::now()
                        .checked_sub(interval)
                        .unwrap_or_else(Instant::now);
                    last_sent = None;
                }
                CaptureCommand::Stop => {
                    recording = false;
                    last_sent = None;
                }
                CaptureCommand::Grab => {
                    if let Some(region) = region {
                        match capture_region(region, capture_cursor) {
                            Ok(image) => {
                                let _ = events.send(CaptureEvent::Frame {
                                    image,
                                    delay_cs: 10,
                                });
                            }
                            Err(error) => {
                                let _ = events.send(CaptureEvent::Error(error));
                            }
                        }
                    }
                }
                CaptureCommand::Shutdown => return,
            }
        }

        if recording
            && let Some(current_region) = region
            && last_capture.elapsed() >= interval
        {
            match capture_region(current_region, capture_cursor) {
                Ok(image) => {
                    let now = Instant::now();
                    let delay_cs = last_sent
                        .map(|last| ((now - last).as_millis() / 10).clamp(2, 100) as u16)
                        .unwrap_or(10);
                    last_sent = Some(now);
                    if events
                        .send(CaptureEvent::Frame { image, delay_cs })
                        .is_err()
                    {
                        return;
                    }
                }
                Err(error) => {
                    let _ = events.send(CaptureEvent::Error(error));
                    recording = false;
                    last_sent = None;
                }
            }
            last_capture = Instant::now();
        }

        thread::sleep(Duration::from_millis(2));
    }
}

#[cfg(target_os = "windows")]
fn capture_region(region: ScreenRegion, capture_cursor: bool) -> Result<RgbaImage, String> {
    use windows_capture::{Bitmap, BitmapInfo, MemoryDc, Rect, ScreenDc, intersect, monitor_rects};

    if !region.is_valid() {
        return Err("The capture area is empty.".to_owned());
    }

    let requested = Rect {
        left: region.x,
        top: region.y,
        right: region.x.saturating_add(region.width as i32),
        bottom: region.y.saturating_add(region.height as i32),
    };
    let (monitor, area) = monitor_rects()?
        .into_iter()
        .filter_map(|monitor| intersect(requested, monitor).map(|area| (monitor, area)))
        .max_by_key(|(_, area)| area.width() as i64 * area.height() as i64)
        .ok_or_else(|| "The capture area is outside every monitor.".to_owned())?;

    let _ = monitor;
    let width = area.width();
    let height = area.height();
    if width <= 0 || height <= 0 {
        return Err("The capture area is empty.".to_owned());
    }

    let screen = ScreenDc::acquire()?;
    let memory = MemoryDc::create(screen.0)?;
    let bitmap = Bitmap::create(screen.0, width, height)?;

    let previous = unsafe { windows_capture::SelectObject(memory.0, bitmap.0) };
    if previous.is_null() || previous == windows_capture::HGDI_ERROR {
        return Err(format!(
            "Could not select the capture bitmap: {}",
            std::io::Error::last_os_error()
        ));
    }

    let blit_ok = unsafe {
        windows_capture::BitBlt(
            memory.0,
            0,
            0,
            width,
            height,
            screen.0,
            area.left,
            area.top,
            windows_capture::SRCCOPY,
        )
    };
    if blit_ok != 0 && capture_cursor {
        unsafe {
            windows_capture::draw_cursor(memory.0, area);
        }
    }
    unsafe {
        windows_capture::SelectObject(memory.0, previous);
    };
    if blit_ok == 0 {
        return Err(format!(
            "BitBlt failed: {}",
            std::io::Error::last_os_error()
        ));
    }

    let mut info = BitmapInfo::top_down_rgba(width, height);
    let mut pixels = vec![0u8; width as usize * height as usize * 4];
    let lines = unsafe {
        windows_capture::GetDIBits(
            memory.0,
            bitmap.0,
            0,
            height as u32,
            pixels.as_mut_ptr().cast(),
            &mut info,
            windows_capture::DIB_RGB_COLORS,
        )
    };
    if lines != height {
        return Err(format!(
            "GetDIBits returned {} of {} lines: {}",
            lines,
            height,
            std::io::Error::last_os_error()
        ));
    }

    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
        pixel[3] = 255;
    }

    RgbaImage::from_raw(width as u32, height as u32, pixels)
        .ok_or_else(|| "Could not allocate the captured image.".to_owned())
}

#[cfg(target_os = "linux")]
fn capture_region(region: ScreenRegion, capture_cursor: bool) -> Result<RgbaImage, String> {
    crate::x11::capture_region(region, capture_cursor)
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn capture_region(_region: ScreenRegion, _capture_cursor: bool) -> Result<RgbaImage, String> {
    Err("Screen capture is only implemented on Windows and X11 Linux.".to_owned())
}

#[cfg(target_os = "windows")]
mod windows_capture {
    use std::{ffi::c_void, mem::size_of, ptr};

    pub type Hdc = *mut c_void;
    pub type Hbitmap = *mut c_void;
    pub type Hgdiobj = *mut c_void;
    pub type Hmonitor = *mut c_void;
    pub type Lparam = isize;

    pub const HGDI_ERROR: Hgdiobj = -1isize as Hgdiobj;
    pub const SRCCOPY: u32 = 0x00CC_0020;
    pub const DIB_RGB_COLORS: u32 = 0;
    pub const BI_RGB: u32 = 0;

    #[repr(C)]
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub struct Rect {
        pub left: i32,
        pub top: i32,
        pub right: i32,
        pub bottom: i32,
    }

    impl Rect {
        pub fn width(self) -> i32 {
            self.right.saturating_sub(self.left)
        }

        pub fn height(self) -> i32 {
            self.bottom.saturating_sub(self.top)
        }
    }

    #[repr(C)]
    #[derive(Clone, Copy, Debug, Default)]
    pub struct Point {
        pub x: i32,
        pub y: i32,
    }

    #[repr(C)]
    struct CursorInfo {
        cb_size: u32,
        flags: u32,
        cursor: *mut c_void,
        screen_position: Point,
    }

    #[repr(C)]
    struct IconInfo {
        is_icon: i32,
        x_hotspot: u32,
        y_hotspot: u32,
        mask: *mut c_void,
        color: *mut c_void,
    }

    const CURSOR_SHOWING: u32 = 0x0001;
    const DI_NORMAL: u32 = 0x0003;

    pub unsafe fn draw_cursor(hdc: Hdc, area: Rect) {
        let mut info = CursorInfo {
            cb_size: size_of::<CursorInfo>() as u32,
            flags: 0,
            cursor: ptr::null_mut(),
            screen_position: Point::default(),
        };
        if unsafe { GetCursorInfo(&mut info) } == 0
            || info.flags & CURSOR_SHOWING == 0
            || info.cursor.is_null()
        {
            return;
        }
        let mut icon = IconInfo {
            is_icon: 0,
            x_hotspot: 0,
            y_hotspot: 0,
            mask: ptr::null_mut(),
            color: ptr::null_mut(),
        };
        if unsafe { GetIconInfo(info.cursor, &mut icon) } == 0 {
            return;
        }
        let x = info.screen_position.x - area.left - icon.x_hotspot as i32;
        let y = info.screen_position.y - area.top - icon.y_hotspot as i32;
        unsafe {
            DrawIconEx(hdc, x, y, info.cursor, 0, 0, 0, ptr::null_mut(), DI_NORMAL);
            if !icon.mask.is_null() {
                DeleteObject(icon.mask);
            }
            if !icon.color.is_null() {
                DeleteObject(icon.color);
            }
        }
    }

    #[repr(C)]
    struct MonitorInfoExW {
        cb_size: u32,
        rc_monitor: Rect,
        rc_work: Rect,
        dw_flags: u32,
        sz_device: [u16; 32],
    }

    impl Default for MonitorInfoExW {
        fn default() -> Self {
            Self {
                cb_size: size_of::<Self>() as u32,
                rc_monitor: Rect::default(),
                rc_work: Rect::default(),
                dw_flags: 0,
                sz_device: [0; 32],
            }
        }
    }

    #[repr(C)]
    struct RgbQuad {
        blue: u8,
        green: u8,
        red: u8,
        reserved: u8,
    }

    #[repr(C)]
    struct BitmapInfoHeader {
        size: u32,
        width: i32,
        height: i32,
        planes: u16,
        bit_count: u16,
        compression: u32,
        size_image: u32,
        x_pels_per_meter: i32,
        y_pels_per_meter: i32,
        colors_used: u32,
        colors_important: u32,
    }

    #[repr(C)]
    pub struct BitmapInfo {
        header: BitmapInfoHeader,
        colors: [RgbQuad; 1],
    }

    impl BitmapInfo {
        pub fn top_down_rgba(width: i32, height: i32) -> Self {
            Self {
                header: BitmapInfoHeader {
                    size: size_of::<BitmapInfoHeader>() as u32,
                    width,
                    height: -height,
                    planes: 1,
                    bit_count: 32,
                    compression: BI_RGB,
                    size_image: 0,
                    x_pels_per_meter: 0,
                    y_pels_per_meter: 0,
                    colors_used: 0,
                    colors_important: 0,
                },
                colors: [RgbQuad {
                    blue: 0,
                    green: 0,
                    red: 0,
                    reserved: 0,
                }],
            }
        }
    }

    pub fn intersect(a: Rect, b: Rect) -> Option<Rect> {
        let rect = Rect {
            left: a.left.max(b.left),
            top: a.top.max(b.top),
            right: a.right.min(b.right),
            bottom: a.bottom.min(b.bottom),
        };
        (rect.width() > 0 && rect.height() > 0).then_some(rect)
    }

    pub fn monitor_rects() -> Result<Vec<Rect>, String> {
        let mut monitors = Vec::new();
        let ok = unsafe {
            EnumDisplayMonitors(
                ptr::null_mut(),
                ptr::null(),
                Some(monitor_enum_proc),
                &mut monitors as *mut Vec<Rect> as Lparam,
            )
        };
        if ok == 0 {
            return Err(format!(
                "Could not enumerate monitors: {}",
                std::io::Error::last_os_error()
            ));
        }
        if monitors.is_empty() {
            return Err("No monitors were found.".to_owned());
        }
        Ok(monitors)
    }

    unsafe extern "system" fn monitor_enum_proc(
        monitor: Hmonitor,
        _hdc: Hdc,
        _clip: *mut Rect,
        data: Lparam,
    ) -> i32 {
        let monitors = unsafe { &mut *(data as *mut Vec<Rect>) };
        let mut info = MonitorInfoExW::default();
        if unsafe { GetMonitorInfoW(monitor, &mut info) } != 0 {
            monitors.push(info.rc_monitor);
        }
        1
    }

    pub struct ScreenDc(pub Hdc);

    impl ScreenDc {
        pub fn acquire() -> Result<Self, String> {
            let hdc = unsafe { GetDC(ptr::null_mut()) };
            if hdc.is_null() {
                Err(format!(
                    "Could not get the screen device context: {}",
                    std::io::Error::last_os_error()
                ))
            } else {
                Ok(Self(hdc))
            }
        }
    }

    impl Drop for ScreenDc {
        fn drop(&mut self) {
            unsafe {
                ReleaseDC(ptr::null_mut(), self.0);
            }
        }
    }

    pub struct MemoryDc(pub Hdc);

    impl MemoryDc {
        pub fn create(compatible: Hdc) -> Result<Self, String> {
            let hdc = unsafe { CreateCompatibleDC(compatible) };
            if hdc.is_null() {
                Err(format!(
                    "Could not create a memory device context: {}",
                    std::io::Error::last_os_error()
                ))
            } else {
                Ok(Self(hdc))
            }
        }
    }

    impl Drop for MemoryDc {
        fn drop(&mut self) {
            unsafe {
                DeleteDC(self.0);
            }
        }
    }

    pub struct Bitmap(pub Hbitmap);

    impl Bitmap {
        pub fn create(compatible: Hdc, width: i32, height: i32) -> Result<Self, String> {
            let bitmap = unsafe { CreateCompatibleBitmap(compatible, width, height) };
            if bitmap.is_null() {
                Err(format!(
                    "Could not create a capture bitmap: {}",
                    std::io::Error::last_os_error()
                ))
            } else {
                Ok(Self(bitmap))
            }
        }
    }

    impl Drop for Bitmap {
        fn drop(&mut self) {
            unsafe {
                DeleteObject(self.0);
            }
        }
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumDisplayMonitors(
            hdc: Hdc,
            clip: *const Rect,
            callback: Option<unsafe extern "system" fn(Hmonitor, Hdc, *mut Rect, Lparam) -> i32>,
            data: Lparam,
        ) -> i32;
        fn GetMonitorInfoW(monitor: Hmonitor, info: *mut MonitorInfoExW) -> i32;
        fn GetDC(hwnd: *mut c_void) -> Hdc;
        fn ReleaseDC(hwnd: *mut c_void, hdc: Hdc) -> i32;
        fn GetCursorInfo(info: *mut CursorInfo) -> i32;
        fn GetIconInfo(icon: *mut c_void, info: *mut IconInfo) -> i32;
        fn DrawIconEx(
            hdc: Hdc,
            x: i32,
            y: i32,
            icon: *mut c_void,
            width: i32,
            height: i32,
            step: i32,
            flicker: *mut c_void,
            flags: u32,
        ) -> i32;
    }

    #[link(name = "gdi32")]
    unsafe extern "system" {
        pub fn CreateCompatibleDC(hdc: Hdc) -> Hdc;
        pub fn CreateCompatibleBitmap(hdc: Hdc, width: i32, height: i32) -> Hbitmap;
        pub fn SelectObject(hdc: Hdc, object: Hgdiobj) -> Hgdiobj;
        pub fn BitBlt(
            dest: Hdc,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            source: Hdc,
            source_x: i32,
            source_y: i32,
            rop: u32,
        ) -> i32;
        pub fn GetDIBits(
            hdc: Hdc,
            bitmap: Hbitmap,
            start: u32,
            lines: u32,
            bits: *mut c_void,
            info: *mut BitmapInfo,
            usage: u32,
        ) -> i32;
        pub fn DeleteObject(object: Hgdiobj) -> i32;
        pub fn DeleteDC(hdc: Hdc) -> i32;
    }
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;

    #[test]
    fn captures_a_screen_region_with_bitblt() {
        let monitors = windows_capture::monitor_rects().unwrap();
        let monitor = monitors[0];
        let width = (monitor.width() as u32).min(32);
        let height = (monitor.height() as u32).min(32);
        let image = capture_region(
            ScreenRegion {
                x: monitor.left,
                y: monitor.top,
                width,
                height,
            },
            false,
        )
        .unwrap();
        assert_eq!(image.dimensions(), (width, height));
        assert!(image.pixels().all(|pixel| pixel.0[3] == 255));
    }

    #[test]
    fn crops_a_region_to_the_monitor() {
        let monitor = windows_capture::Rect {
            left: 0,
            top: 0,
            right: 100,
            bottom: 80,
        };
        let requested = windows_capture::Rect {
            left: -20,
            top: 10,
            right: 30,
            bottom: 200,
        };
        let overlap = windows_capture::intersect(requested, monitor).unwrap();
        assert_eq!(
            overlap,
            windows_capture::Rect {
                left: 0,
                top: 10,
                right: 30,
                bottom: 80
            }
        );
    }
}
