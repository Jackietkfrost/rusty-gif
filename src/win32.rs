#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::{ffi::c_void, mem::size_of};

pub type Bool = i32;
pub type Dword = u32;
pub type Hbrush = *mut c_void;
pub type Hdc = *mut c_void;
pub type Hgdiobj = *mut c_void;
pub type Hicon = *mut c_void;
pub type Hinstance = *mut c_void;
pub type Hmenu = *mut c_void;
pub type Hwnd = *mut c_void;
pub type Hcursor = *mut c_void;
pub type Lparam = isize;
pub type Lpcwstr = *const u16;
pub type Lresult = isize;
pub type Lpwstr = *mut u16;
pub type Uint = u32;
pub type Wparam = usize;

pub type WndProc = unsafe extern "system" fn(Hwnd, Uint, Wparam, Lparam) -> Lresult;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SystemTime {
    pub year: u16,
    pub month: u16,
    pub day_of_week: u16,
    pub day: u16,
    pub hour: u16,
    pub minute: u16,
    pub second: u16,
    pub milliseconds: u16,
}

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
        self.right - self.left
    }

    pub fn height(self) -> i32 {
        self.bottom - self.top
    }
}

#[repr(C)]
pub struct Msg {
    pub hwnd: Hwnd,
    pub message: Uint,
    pub w_param: Wparam,
    pub l_param: Lparam,
    pub time: Dword,
    pub pt: Point,
    pub private: Dword,
}

#[repr(C)]
pub struct WndClassW {
    pub style: Uint,
    pub lpfnWndProc: Option<WndProc>,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: Hinstance,
    pub hIcon: Hicon,
    pub hCursor: Hcursor,
    pub hbrBackground: Hbrush,
    pub lpszMenuName: Lpcwstr,
    pub lpszClassName: Lpcwstr,
}

#[repr(C)]
pub struct CreateStructW {
    pub lpCreateParams: *mut c_void,
    pub hInstance: Hinstance,
    pub hMenu: Hmenu,
    pub hwndParent: Hwnd,
    pub cy: i32,
    pub cx: i32,
    pub y: i32,
    pub x: i32,
    pub style: i32,
    pub lpszName: Lpcwstr,
    pub lpszClass: Lpcwstr,
    pub dwExStyle: Dword,
}

#[repr(C)]
pub struct PaintStruct {
    pub hdc: Hdc,
    pub fErase: Bool,
    pub rcPaint: Rect,
    pub fRestore: Bool,
    pub fIncUpdate: Bool,
    pub rgbReserved: [u8; 32],
}

#[repr(C)]
pub struct MinMaxInfo {
    pub ptReserved: Point,
    pub ptMaxSize: Point,
    pub ptMaxPosition: Point,
    pub ptMinTrackSize: Point,
    pub ptMaxTrackSize: Point,
}

#[repr(C)]
pub struct ScrollInfo {
    pub cbSize: Uint,
    pub fMask: Uint,
    pub nMin: i32,
    pub nMax: i32,
    pub nPage: Uint,
    pub nPos: i32,
    pub nTrackPos: i32,
}

impl Default for ScrollInfo {
    fn default() -> Self {
        Self {
            cbSize: size_of::<Self>() as Uint,
            fMask: 0,
            nMin: 0,
            nMax: 0,
            nPage: 0,
            nPos: 0,
            nTrackPos: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Accel {
    pub flags: u8,
    pub key: u16,
    pub command: u16,
}

#[repr(C)]
pub struct RgbQuad {
    pub blue: u8,
    pub green: u8,
    pub red: u8,
    pub reserved: u8,
}

#[repr(C)]
pub struct BitmapInfoHeader {
    pub size: Dword,
    pub width: i32,
    pub height: i32,
    pub planes: u16,
    pub bit_count: u16,
    pub compression: Dword,
    pub size_image: Dword,
    pub x_pels_per_meter: i32,
    pub y_pels_per_meter: i32,
    pub colors_used: Dword,
    pub colors_important: Dword,
}

#[repr(C)]
pub struct BitmapInfo {
    pub header: BitmapInfoHeader,
    pub colors: [RgbQuad; 1],
}

impl BitmapInfo {
    pub fn bgra_top_down(width: i32, height: i32) -> Self {
        Self {
            header: BitmapInfoHeader {
                size: size_of::<BitmapInfoHeader>() as Dword,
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

#[repr(C)]
pub struct OpenFileNameW {
    pub struct_size: Dword,
    pub owner: Hwnd,
    pub instance: Hinstance,
    pub filter: Lpcwstr,
    pub custom_filter: Lpwstr,
    pub max_custom_filter: Dword,
    pub filter_index: Dword,
    pub file: Lpwstr,
    pub max_file: Dword,
    pub file_title: Lpwstr,
    pub max_file_title: Dword,
    pub initial_dir: Lpcwstr,
    pub title: Lpcwstr,
    pub flags: Dword,
    pub file_offset: u16,
    pub file_extension: u16,
    pub default_extension: Lpcwstr,
    pub custom_data: Lparam,
    pub hook: *mut c_void,
    pub template_name: Lpcwstr,
    pub reserved: *mut c_void,
    pub reserved2: Dword,
    pub flags_ex: Dword,
}

impl OpenFileNameW {
    pub fn new(owner: Hwnd, file: Lpwstr, max_file: Dword) -> Self {
        Self {
            struct_size: size_of::<Self>() as Dword,
            owner,
            instance: std::ptr::null_mut(),
            filter: std::ptr::null(),
            custom_filter: std::ptr::null_mut(),
            max_custom_filter: 0,
            filter_index: 0,
            file,
            max_file,
            file_title: std::ptr::null_mut(),
            max_file_title: 0,
            initial_dir: std::ptr::null(),
            title: std::ptr::null(),
            flags: 0,
            file_offset: 0,
            file_extension: 0,
            default_extension: std::ptr::null(),
            custom_data: 0,
            hook: std::ptr::null_mut(),
            template_name: std::ptr::null(),
            reserved: std::ptr::null_mut(),
            reserved2: 0,
            flags_ex: 0,
        }
    }
}

pub const WM_NCCREATE: Uint = 0x0081;
pub const WM_CREATE: Uint = 0x0001;
pub const WM_DESTROY: Uint = 0x0002;
pub const WM_MOVE: Uint = 0x0003;
pub const WM_SIZE: Uint = 0x0005;
pub const WM_PAINT: Uint = 0x000F;
pub const WM_CLOSE: Uint = 0x0010;
pub const WM_ERASEBKGND: Uint = 0x0014;
pub const WM_GETMINMAXINFO: Uint = 0x0024;
pub const WM_NCHITTEST: Uint = 0x0084;
pub const WM_COMMAND: Uint = 0x0111;
pub const WM_HSCROLL: Uint = 0x0114;
pub const WM_TIMER: Uint = 0x0113;
pub const WM_LBUTTONDOWN: Uint = 0x0201;
pub const WM_LBUTTONUP: Uint = 0x0202;
pub const WM_MOUSEMOVE: Uint = 0x0200;
pub const WM_RBUTTONUP: Uint = 0x0205;
pub const WM_MOUSEWHEEL: Uint = 0x020A;
pub const WM_KEYDOWN: Uint = 0x0100;
pub const WM_DPICHANGED: Uint = 0x02E0;

pub const WS_CHILD: Dword = 0x4000_0000;
pub const WS_VISIBLE: Dword = 0x1000_0000;
pub const WS_TABSTOP: Dword = 0x0001_0000;
pub const WS_HSCROLL: Dword = 0x0010_0000;
pub const WS_OVERLAPPEDWINDOW: Dword = 0x00CF_0000;
pub const WS_POPUP: Dword = 0x8000_0000;
pub const WS_EX_LAYERED: Dword = 0x0008_0000;
pub const WS_EX_TOPMOST: Dword = 0x0000_0008;

pub const BS_PUSHBUTTON: Dword = 0x0000_0000;
pub const SS_LEFT: Dword = 0x0000_0000;

pub const SW_SHOW: i32 = 5;
pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_MAXIMIZE: i32 = 3;
pub const SW_RESTORE: i32 = 9;
pub const CW_USEDEFAULT: i32 = 0x8000_0000u32 as i32;

pub const FVIRTKEY: u8 = 0x01;
pub const FCONTROL: u8 = 0x08;
pub const VK_ESCAPE: usize = 0x1B;
pub const VK_F1: u16 = 0x70;

pub const WM_QUIT: Uint = 0x0012;
pub const LWA_COLORKEY: Dword = 0x0000_0001;
pub const LWA_ALPHA: Dword = 0x0000_0002;
pub const GWLP_USERDATA: i32 = -21;
pub const COLOR_BTNFACE: i32 = 15;
pub const COLOR_WINDOW: i32 = 5;
pub const COLOR_WINDOWFRAME: i32 = 6;
pub const COLOR_WINDOWTEXT: i32 = 8;
pub const COLOR_HIGHLIGHT: i32 = 13;
pub const COLOR_HIGHLIGHTTEXT: i32 = 14;
pub const COLOR_GRAYTEXT: i32 = 17;
pub const COLOR_BTNTEXT: i32 = 18;
pub const SWP_NOZORDER: Uint = 0x0004;
pub const SWP_NOACTIVATE: Uint = 0x0010;
pub const HTTRANSPARENT: Lresult = -1;
pub const HTCLIENT: Lresult = 1;
pub const HTCAPTION: Lresult = 2;
pub const HTLEFT: Lresult = 10;
pub const HTRIGHT: Lresult = 11;
pub const HTTOP: Lresult = 12;
pub const HTTOPLEFT: Lresult = 13;
pub const HTTOPRIGHT: Lresult = 14;
pub const HTBOTTOM: Lresult = 15;
pub const HTBOTTOMLEFT: Lresult = 16;
pub const HTBOTTOMRIGHT: Lresult = 17;
pub const IDC_ARROW: Lpcwstr = 32512usize as Lpcwstr;
pub const IDC_CROSS: Lpcwstr = 32515usize as Lpcwstr;
pub const SM_XVIRTUALSCREEN: i32 = 76;
pub const SM_YVIRTUALSCREEN: i32 = 77;
pub const SM_CXVIRTUALSCREEN: i32 = 78;
pub const SM_CYVIRTUALSCREEN: i32 = 79;
pub const DEFAULT_GUI_FONT: i32 = 17;
pub const TRANSPARENT: i32 = 1;
pub const MB_ICONERROR: Dword = 0x0000_0010;

pub const SB_HORZ: i32 = 0;
pub const SIF_ALL: Uint = 0x17;
pub const SB_LINELEFT: u32 = 0;
pub const SB_LINERIGHT: u32 = 1;
pub const SB_PAGELEFT: u32 = 2;
pub const SB_PAGERIGHT: u32 = 3;
pub const SB_THUMBPOSITION: u32 = 4;
pub const SB_THUMBTRACK: u32 = 5;
pub const SB_LEFT: u32 = 6;
pub const SB_RIGHT: u32 = 7;

pub const MF_STRING: Uint = 0x0000_0000;
pub const MF_CHECKED: Uint = 0x0000_0008;
pub const MF_SEPARATOR: Uint = 0x0000_0800;
pub const TPM_RETURNCMD: Uint = 0x0100;
pub const TPM_LEFTALIGN: Uint = 0x0000;
pub const TPM_TOPALIGN: Uint = 0x0000;

pub const OFN_OVERWRITEPROMPT: Dword = 0x0000_0002;
pub const OFN_HIDEREADONLY: Dword = 0x0000_0004;
pub const OFN_NOCHANGEDIR: Dword = 0x0000_0008;
pub const OFN_PATHMUSTEXIST: Dword = 0x0000_0800;
pub const OFN_FILEMUSTEXIST: Dword = 0x0000_1000;

pub const DT_LEFT: Uint = 0x0000;
pub const DT_CENTER: Uint = 0x0001;
pub const DT_RIGHT: Uint = 0x0002;
pub const DT_VCENTER: Uint = 0x0004;
pub const DT_SINGLELINE: Uint = 0x0020;
pub const DT_END_ELLIPSIS: Uint = 0x8000;

pub const RGN_DIFF: i32 = 4;
pub const BI_RGB: Dword = 0;
pub const DIB_RGB_COLORS: Uint = 0;
pub const SRCCOPY: Dword = 0x00CC_0020;

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn rgb(red: u8, green: u8, blue: u8) -> Dword {
    red as Dword | ((green as Dword) << 8) | ((blue as Dword) << 16)
}

#[link(name = "kernel32")]
unsafe extern "system" {
    pub fn GetModuleHandleW(name: Lpcwstr) -> Hinstance;
    pub fn GetLocalTime(time: *mut SystemTime);
}

#[link(name = "user32")]
unsafe extern "system" {
    pub fn RegisterClassW(class: *const WndClassW) -> u16;
    pub fn CreateWindowExW(
        ex_style: Dword,
        class_name: Lpcwstr,
        window_name: Lpcwstr,
        style: Dword,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Hwnd,
        menu: Hmenu,
        instance: Hinstance,
        param: *mut c_void,
    ) -> Hwnd;
    pub fn DestroyWindow(hwnd: Hwnd) -> Bool;
    pub fn DefWindowProcW(hwnd: Hwnd, msg: Uint, wparam: Wparam, lparam: Lparam) -> Lresult;
    pub fn ShowWindow(hwnd: Hwnd, command: i32) -> Bool;
    pub fn UpdateWindow(hwnd: Hwnd) -> Bool;
    pub fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: Uint, max: Uint) -> Bool;
    pub fn TranslateMessage(msg: *const Msg) -> Bool;
    pub fn DispatchMessageW(msg: *const Msg) -> Lresult;
    pub fn PostQuitMessage(code: i32);
    pub fn SetTimer(hwnd: Hwnd, id: usize, elapse: Uint, proc: *mut c_void) -> usize;
    pub fn KillTimer(hwnd: Hwnd, id: usize) -> Bool;
    pub fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> Bool;
    pub fn ClientToScreen(hwnd: Hwnd, point: *mut Point) -> Bool;
    pub fn ScreenToClient(hwnd: Hwnd, point: *mut Point) -> Bool;
    pub fn MoveWindow(hwnd: Hwnd, x: i32, y: i32, w: i32, h: i32, repaint: Bool) -> Bool;
    pub fn GetWindowRect(hwnd: Hwnd, rect: *mut Rect) -> Bool;
    pub fn SetLayeredWindowAttributes(
        hwnd: Hwnd,
        color_key: Dword,
        alpha: u8,
        flags: Dword,
    ) -> Bool;
    pub fn SetWindowTextW(hwnd: Hwnd, text: Lpcwstr) -> Bool;
    pub fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
    pub fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, value: isize) -> isize;
    pub fn LoadCursorW(instance: Hinstance, name: Lpcwstr) -> Hcursor;
    pub fn MessageBoxW(hwnd: Hwnd, text: Lpcwstr, caption: Lpcwstr, flags: Dword) -> i32;
    pub fn BeginPaint(hwnd: Hwnd, paint: *mut PaintStruct) -> Hdc;
    pub fn EndPaint(hwnd: Hwnd, paint: *const PaintStruct) -> Bool;
    pub fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: Bool) -> Bool;
    pub fn EnableWindow(hwnd: Hwnd, enable: Bool) -> Bool;
    pub fn IsWindow(hwnd: Hwnd) -> Bool;
    pub fn SetForegroundWindow(hwnd: Hwnd) -> Bool;
    pub fn GetSysColorBrush(index: i32) -> Hbrush;
    pub fn FillRect(hdc: Hdc, rect: *const Rect, brush: Hbrush) -> i32;
    pub fn DrawTextW(hdc: Hdc, text: Lpcwstr, count: i32, rect: *mut Rect, format: Uint) -> i32;
    pub fn FrameRect(hdc: Hdc, rect: *const Rect, brush: Hbrush) -> i32;
    pub fn CreatePopupMenu() -> Hmenu;
    pub fn AppendMenuW(menu: Hmenu, flags: Uint, id: usize, item: Lpcwstr) -> Bool;
    pub fn TrackPopupMenu(
        menu: Hmenu,
        flags: Uint,
        x: i32,
        y: i32,
        reserved: i32,
        hwnd: Hwnd,
        rect: *const Rect,
    ) -> i32;
    pub fn DestroyMenu(menu: Hmenu) -> Bool;
    pub fn GetCursorPos(point: *mut Point) -> Bool;
    pub fn SetScrollInfo(hwnd: Hwnd, bar: i32, info: *const ScrollInfo, redraw: Bool) -> i32;
    pub fn GetScrollInfo(hwnd: Hwnd, bar: i32, info: *mut ScrollInfo) -> Bool;
    pub fn SetScrollRange(hwnd: Hwnd, bar: i32, min: i32, max: i32, redraw: Bool) -> Bool;
    pub fn SetScrollPos(hwnd: Hwnd, bar: i32, pos: i32, redraw: Bool) -> i32;
    pub fn SetFocus(hwnd: Hwnd) -> Hwnd;
    pub fn GetSysColor(index: i32) -> Dword;
    pub fn SetWindowPos(
        hwnd: Hwnd,
        insert_after: Hwnd,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        flags: Uint,
    ) -> Bool;
    pub fn SetProcessDpiAwarenessContext(context: *mut c_void) -> Bool;
    pub fn SetProcessDPIAware() -> Bool;
    pub fn CreateAcceleratorTableW(accel: *const Accel, count: i32) -> Hmenu;
    pub fn TranslateAcceleratorW(hwnd: Hwnd, accel: Hmenu, msg: *mut Msg) -> i32;
    pub fn DestroyAcceleratorTable(accel: Hmenu) -> Bool;
    pub fn GetSystemMetrics(index: i32) -> i32;
    pub fn GetDpiForWindow(hwnd: Hwnd) -> Uint;
    pub fn GetDpiForSystem() -> Uint;
    pub fn SendMessageW(hwnd: Hwnd, msg: Uint, wparam: Wparam, lparam: Lparam) -> Lresult;
    pub fn SetWindowRgn(hwnd: Hwnd, region: *mut c_void, redraw: Bool) -> i32;
}

pub const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: *mut c_void = -4isize as *mut c_void;

#[link(name = "gdi32")]
unsafe extern "system" {
    pub fn CreateSolidBrush(color: Dword) -> Hbrush;
    pub fn CreateRectRgn(left: i32, top: i32, right: i32, bottom: i32) -> *mut c_void;
    pub fn CombineRgn(
        dest: *mut c_void,
        source1: *mut c_void,
        source2: *mut c_void,
        mode: i32,
    ) -> i32;
    pub fn SetBkMode(hdc: Hdc, mode: i32) -> i32;
    pub fn SetTextColor(hdc: Hdc, color: Dword) -> Dword;
    pub fn GetStockObject(object: i32) -> Hgdiobj;
    pub fn SelectObject(hdc: Hdc, object: Hgdiobj) -> Hgdiobj;
    pub fn DeleteObject(object: Hgdiobj) -> Bool;
    pub fn StretchDIBits(
        hdc: Hdc,
        x_dest: i32,
        y_dest: i32,
        w_dest: i32,
        h_dest: i32,
        x_src: i32,
        y_src: i32,
        w_src: i32,
        h_src: i32,
        bits: *const c_void,
        info: *const BitmapInfo,
        usage: Uint,
        rop: Dword,
    ) -> i32;
}

#[link(name = "comdlg32")]
unsafe extern "system" {
    pub fn GetSaveFileNameW(dialog: *mut OpenFileNameW) -> Bool;
    pub fn GetOpenFileNameW(dialog: *mut OpenFileNameW) -> Bool;
}

#[link(name = "dwmapi")]
unsafe extern "system" {
    pub fn DwmSetWindowAttribute(
        hwnd: Hwnd,
        attribute: Dword,
        value: *const c_void,
        size: Dword,
    ) -> i32;
}

pub const DWMWA_USE_IMMERSIVE_DARK_MODE: Dword = 20;
pub const DWMWA_WINDOW_CORNER_PREFERENCE: Dword = 33;
pub const DWMWA_BORDER_COLOR: Dword = 34;
pub const DWMWA_CAPTION_COLOR: Dword = 35;
pub const DWMWA_TEXT_COLOR: Dword = 36;
pub const DWMWCP_ROUND: Dword = 2;
