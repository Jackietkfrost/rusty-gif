#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::{ffi::c_void, mem::size_of};

use image::RgbaImage;

pub type Atom = u64;
pub type Bool = i32;
pub type Colormap = u64;
pub type Display = *mut c_void;
pub type Drawable = u64;
pub type Font = u64;
pub type Gc = *mut c_void;
pub type KeySym = u64;
pub type Pixmap = u64;
pub type Visual = *mut c_void;
pub type Window = u64;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct XColor {
    pub pixel: u64,
    pub red: u16,
    pub green: u16,
    pub blue: u16,
    pub flags: i8,
    pub pad: i8,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct XRectangle {
    pub x: i16,
    pub y: i16,
    pub width: u16,
    pub height: u16,
}

#[repr(C)]
pub struct XImageFunctions {
    pub create_image: *mut c_void,
    pub destroy_image: Option<unsafe extern "C" fn(*mut XImage) -> i32>,
    pub get_pixel: *mut c_void,
    pub put_pixel: *mut c_void,
    pub sub_image: *mut c_void,
    pub add_pixel: *mut c_void,
}

#[repr(C)]
pub struct XImage {
    pub width: i32,
    pub height: i32,
    pub xoffset: i32,
    pub format: i32,
    pub data: *mut u8,
    pub byte_order: i32,
    pub bitmap_unit: i32,
    pub bitmap_bit_order: i32,
    pub bitmap_pad: i32,
    pub depth: i32,
    pub bytes_per_line: i32,
    pub bits_per_pixel: i32,
    pub red_mask: u64,
    pub green_mask: u64,
    pub blue_mask: u64,
    pub obdata: *mut c_void,
    pub f: XImageFunctions,
}

#[repr(C, align(8))]
pub struct XEvent {
    pub pad: [u8; 192],
}

#[repr(C)]
pub struct XAnyEvent {
    pub kind: i32,
    pub serial: u64,
    pub send_event: i32,
    pub display: Display,
    pub window: Window,
}

#[repr(C)]
pub struct XExposeEvent {
    pub kind: i32,
    pub serial: u64,
    pub send_event: i32,
    pub display: Display,
    pub window: Window,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub count: i32,
}

#[repr(C)]
pub struct XButtonEvent {
    pub kind: i32,
    pub serial: u64,
    pub send_event: i32,
    pub display: Display,
    pub window: Window,
    pub root: Window,
    pub subwindow: Window,
    pub time: u64,
    pub x: i32,
    pub y: i32,
    pub x_root: i32,
    pub y_root: i32,
    pub state: u32,
    pub button: u32,
    pub same_screen: i32,
}

#[repr(C)]
pub struct XMotionEvent {
    pub kind: i32,
    pub serial: u64,
    pub send_event: i32,
    pub display: Display,
    pub window: Window,
    pub root: Window,
    pub subwindow: Window,
    pub time: u64,
    pub x: i32,
    pub y: i32,
    pub x_root: i32,
    pub y_root: i32,
    pub state: u32,
    pub is_hint: i8,
    pub same_screen: i32,
}

#[repr(C)]
pub struct XKeyEvent {
    pub kind: i32,
    pub serial: u64,
    pub send_event: i32,
    pub display: Display,
    pub window: Window,
    pub root: Window,
    pub subwindow: Window,
    pub time: u64,
    pub x: i32,
    pub y: i32,
    pub x_root: i32,
    pub y_root: i32,
    pub state: u32,
    pub keycode: u32,
    pub same_screen: i32,
}

#[repr(C)]
pub struct XConfigureEvent {
    pub kind: i32,
    pub serial: u64,
    pub send_event: i32,
    pub display: Display,
    pub event: Window,
    pub window: Window,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub border_width: i32,
    pub above: Window,
    pub override_redirect: i32,
}

#[repr(C)]
pub struct XDestroyWindowEvent {
    pub kind: i32,
    pub serial: u64,
    pub send_event: i32,
    pub display: Display,
    pub event: Window,
    pub window: Window,
}

#[repr(C)]
pub struct XClientMessageEvent {
    pub kind: i32,
    pub serial: u64,
    pub send_event: i32,
    pub display: Display,
    pub window: Window,
    pub message_type: Atom,
    pub format: i32,
    pub data: [u64; 5],
}

pub const NONE: Window = 0;
pub const ALL_PLANES: u64 = u64::MAX;
pub const ZPIXMAP: i32 = 2;
pub const LSB_FIRST: i32 = 0;

pub const KEY_PRESS: i32 = 2;
pub const BUTTON_PRESS: i32 = 4;
pub const BUTTON_RELEASE: i32 = 5;
pub const MOTION_NOTIFY: i32 = 6;
pub const EXPOSE: i32 = 12;
pub const DESTROY_NOTIFY: i32 = 17;
pub const CONFIGURE_NOTIFY: i32 = 22;
pub const CLIENT_MESSAGE: i32 = 33;

pub const KEY_PRESS_MASK: u64 = 1 << 0;
pub const BUTTON_PRESS_MASK: u64 = 1 << 2;
pub const BUTTON_RELEASE_MASK: u64 = 1 << 3;
pub const POINTER_MOTION_MASK: u64 = 1 << 6;
pub const EXPOSURE_MASK: u64 = 1 << 15;
pub const STRUCTURE_NOTIFY_MASK: u64 = 1 << 17;
pub const FOCUS_CHANGE_MASK: u64 = 1 << 21;

pub const BUTTON1: u32 = 1;
pub const BUTTON3: u32 = 3;
pub const BUTTON4: u32 = 4;
pub const BUTTON5: u32 = 5;
pub const SHIFT_MASK: u32 = 1;
pub const CONTROL_MASK: u32 = 4;

pub const SHAPE_BOUNDING: i32 = 0;
pub const SHAPE_SET: i32 = 0;
pub const SHAPE_UNSORTED: i32 = 0;

pub const PROP_MODE_REPLACE: i32 = 0;
pub const XA_ATOM: Atom = 4;
pub const FOCUS_REVERT_TO_PARENT: i32 = 2;
pub const CURRENT_TIME: u64 = 0;

pub const XK_ESCAPE: KeySym = 0xFF1B;
pub const XK_F1: KeySym = 0xFFBE;
pub const XK_F2: KeySym = 0xFFBF;
pub const XK_F3: KeySym = 0xFFC0;
pub const XK_LEFT: KeySym = 0xFF51;
pub const XK_RIGHT: KeySym = 0xFF53;
pub const XK_HOME: KeySym = 0xFF50;
pub const XK_END: KeySym = 0xFF57;
pub const XK_DELETE: KeySym = 0xFFFF;

pub fn event_kind(event: &XEvent) -> i32 {
    i32::from_ne_bytes([event.pad[0], event.pad[1], event.pad[2], event.pad[3]])
}

pub fn as_expose(event: &XEvent) -> &XExposeEvent {
    unsafe { &*(event as *const XEvent as *const XExposeEvent) }
}

pub fn as_button(event: &XEvent) -> &XButtonEvent {
    unsafe { &*(event as *const XEvent as *const XButtonEvent) }
}

pub fn as_motion(event: &XEvent) -> &XMotionEvent {
    unsafe { &*(event as *const XEvent as *const XMotionEvent) }
}

pub fn as_key(event: &XEvent) -> &XKeyEvent {
    unsafe { &*(event as *const XEvent as *const XKeyEvent) }
}

pub fn as_configure(event: &XEvent) -> &XConfigureEvent {
    unsafe { &*(event as *const XEvent as *const XConfigureEvent) }
}

pub fn as_client(event: &XEvent) -> &XClientMessageEvent {
    unsafe { &*(event as *const XEvent as *const XClientMessageEvent) }
}

pub fn as_destroy(event: &XEvent) -> &XDestroyWindowEvent {
    unsafe { &*(event as *const XEvent as *const XDestroyWindowEvent) }
}

pub fn color(display: Display, screen: i32, spec: &str) -> u64 {
    let spec = std::ffi::CString::new(spec).unwrap_or_default();
    let mut color = XColor::default();
    unsafe {
        let colormap = XDefaultColormap(display, screen);
        if XParseColor(display, colormap, spec.as_ptr(), &mut color) != 0
            && XAllocColor(display, colormap, &mut color) != 0
        {
            color.pixel
        } else {
            XBlackPixel(display, screen)
        }
    }
}

pub fn text_bytes(text: &str) -> Vec<u8> {
    text.as_bytes().to_vec()
}

pub fn capture_region(
    region: crate::capture::ScreenRegion,
    capture_cursor: bool,
) -> Result<RgbaImage, String> {
    if !region.is_valid() {
        return Err("The capture area is empty.".to_owned());
    }
    unsafe {
        let display = XOpenDisplay(std::ptr::null());
        if display.is_null() {
            return Err("Could not open the X11 display.".to_owned());
        }
        let guard = DisplayGuard(display);
        let root = XRootWindow(display, XDefaultScreen(display));
        let image = XGetImage(
            display,
            root,
            region.x,
            region.y,
            region.width,
            region.height,
            ALL_PLANES,
            ZPIXMAP,
        );
        if image.is_null() {
            return Err("XGetImage failed.".to_owned());
        }

        let image_ref = &*image;
        let width = image_ref.width as u32;
        let height = image_ref.height as u32;
        let bytes_per_pixel = (image_ref.bits_per_pixel / 8).max(1) as usize;
        let mut pixels = vec![0u8; width as usize * height as usize * 4];
        for y in 0..height as i32 {
            for x in 0..width as i32 {
                let offset = y as isize * image_ref.bytes_per_line as isize
                    + x as isize * bytes_per_pixel as isize;
                let mut value = 0u64;
                for byte in 0..bytes_per_pixel {
                    let raw = *image_ref.data.offset(offset + byte as isize) as u64;
                    if image_ref.byte_order == LSB_FIRST {
                        value |= raw << (byte * 8);
                    } else {
                        value |= raw << ((bytes_per_pixel - 1 - byte) * 8);
                    }
                }
                let index = (y as usize * width as usize + x as usize) * 4;
                pixels[index] = component(value, image_ref.red_mask);
                pixels[index + 1] = component(value, image_ref.green_mask);
                pixels[index + 2] = component(value, image_ref.blue_mask);
                pixels[index + 3] = 255;
            }
        }

        if capture_cursor {
            draw_cursor(display, root, region, &mut pixels, width, height);
        }

        if let Some(destroy) = image_ref.f.destroy_image {
            destroy(image);
        }
        drop(guard);
        RgbaImage::from_raw(width, height, pixels)
            .ok_or_else(|| "Could not build the captured image.".to_owned())
    }
}

unsafe fn draw_cursor(
    display: Display,
    root: Window,
    region: crate::capture::ScreenRegion,
    pixels: &mut [u8],
    width: u32,
    height: u32,
) {
    let mut root_return = 0;
    let mut child_return = 0;
    let mut root_x = 0;
    let mut root_y = 0;
    let mut win_x = 0;
    let mut win_y = 0;
    let mut mask = 0;
    if unsafe {
        XQueryPointer(
            display,
            root,
            &mut root_return,
            &mut child_return,
            &mut root_x,
            &mut root_y,
            &mut win_x,
            &mut win_y,
            &mut mask,
        )
    } == 0
    {
        return;
    }
    let x = root_x - region.x;
    let y = root_y - region.y;
    for dy in 0..14i32 {
        for dx in 0..8i32 {
            if dx > dy / 2 {
                continue;
            }
            let px = x + dx;
            let py = y + dy;
            if px < 0 || py < 0 || px >= width as i32 || py >= height as i32 {
                continue;
            }
            let index = (py as usize * width as usize + px as usize) * 4;
            let outline = dx == 0 || dy == 0 || dx == dy / 2;
            let value = if outline { 0 } else { 255 };
            pixels[index] = value;
            pixels[index + 1] = value;
            pixels[index + 2] = value;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn draw_rgb_image(
    display: Display,
    drawable: Drawable,
    gc: Gc,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
    image: &image::RgbImage,
) {
    if width == 0 || height == 0 {
        return;
    }
    let thumbnail = image::imageops::thumbnail(image, width, height);
    let image_width = thumbnail.width();
    let image_height = thumbnail.height();
    let bytes = image_width as usize * image_height as usize * 4;
    unsafe {
        let data = malloc(bytes) as *mut u8;
        if data.is_null() {
            return;
        }
        for (index, pixel) in thumbnail.pixels().enumerate() {
            let out = index * 4;
            *data.add(out) = pixel[2];
            *data.add(out + 1) = pixel[1];
            *data.add(out + 2) = pixel[0];
            *data.add(out + 3) = 0;
        }
        let screen = XDefaultScreen(display);
        let visual = XDefaultVisual(display, screen);
        let depth = XDefaultDepth(display, screen) as u32;
        let image = XCreateImage(
            display,
            visual,
            depth,
            ZPIXMAP,
            0,
            data as *mut i8,
            image_width,
            image_height,
            32,
            (image_width * 4) as i32,
        );
        if !image.is_null() {
            let dest_x = x + (width as i32 - image_width as i32) / 2;
            let dest_y = y + (height as i32 - image_height as i32) / 2;
            XPutImage(
                display,
                drawable,
                gc,
                image,
                0,
                0,
                dest_x,
                dest_y,
                image_width,
                image_height,
            );
            if let Some(destroy) = (*image).f.destroy_image {
                destroy(image);
            }
        }
    }
}

fn component(value: u64, mask: u64) -> u8 {
    if mask == 0 {
        return 0;
    }
    let shift = mask.trailing_zeros();
    let bits = mask.count_ones();
    let raw = (value & mask) >> shift;
    let max = if bits >= 64 {
        u64::MAX
    } else {
        (1u64 << bits) - 1
    };
    ((raw * 255) / max) as u8
}

struct DisplayGuard(Display);

impl Drop for DisplayGuard {
    fn drop(&mut self) {
        unsafe {
            XCloseDisplay(self.0);
        }
    }
}

pub const _SIZE_CHECK: usize = size_of::<XEvent>();

#[link(name = "X11")]
unsafe extern "C" {
    pub fn XOpenDisplay(name: *const i8) -> Display;
    pub fn XCloseDisplay(display: Display) -> i32;
    pub fn XDefaultScreen(display: Display) -> i32;
    pub fn XRootWindow(display: Display, screen: i32) -> Window;
    pub fn XDefaultColormap(display: Display, screen: i32) -> Colormap;
    pub fn XDefaultVisual(display: Display, screen: i32) -> Visual;
    pub fn XDefaultDepth(display: Display, screen: i32) -> i32;
    pub fn XBlackPixel(display: Display, screen: i32) -> u64;
    pub fn XWhitePixel(display: Display, screen: i32) -> u64;
    pub fn XCreateSimpleWindow(
        display: Display,
        parent: Window,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        border_width: u32,
        border: u64,
        background: u64,
    ) -> Window;
    pub fn XDestroyWindow(display: Display, window: Window) -> i32;
    pub fn XMapWindow(display: Display, window: Window) -> i32;
    pub fn XUnmapWindow(display: Display, window: Window) -> i32;
    pub fn XStoreName(display: Display, window: Window, name: *const i8) -> i32;
    pub fn XInternAtom(display: Display, name: *const i8, only_if_exists: Bool) -> Atom;
    pub fn XSetWMProtocols(
        display: Display,
        window: Window,
        protocols: *mut Atom,
        count: i32,
    ) -> i32;
    pub fn XSelectInput(display: Display, window: Window, mask: u64) -> i32;
    pub fn XNextEvent(display: Display, event: *mut XEvent) -> i32;
    pub fn XPending(display: Display) -> i32;
    pub fn XFlush(display: Display) -> i32;
    pub fn XSync(display: Display, discard: Bool) -> i32;
    pub fn XCreateGC(
        display: Display,
        drawable: Drawable,
        value_mask: u64,
        values: *mut c_void,
    ) -> Gc;
    pub fn XFreeGC(display: Display, gc: Gc) -> i32;
    pub fn XSetForeground(display: Display, gc: Gc, pixel: u64) -> i32;
    pub fn XSetBackground(display: Display, gc: Gc, pixel: u64) -> i32;
    pub fn XSetFont(display: Display, gc: Gc, font: Font) -> i32;
    pub fn XFillRectangle(
        display: Display,
        drawable: Drawable,
        gc: Gc,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
    ) -> i32;
    pub fn XDrawRectangle(
        display: Display,
        drawable: Drawable,
        gc: Gc,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
    ) -> i32;
    pub fn XDrawLine(
        display: Display,
        drawable: Drawable,
        gc: Gc,
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
    ) -> i32;
    pub fn XDrawString(
        display: Display,
        drawable: Drawable,
        gc: Gc,
        x: i32,
        y: i32,
        text: *const i8,
        length: i32,
    ) -> i32;
    pub fn XLoadFont(display: Display, name: *const i8) -> Font;
    pub fn XParseColor(
        display: Display,
        colormap: Colormap,
        spec: *const i8,
        color: *mut XColor,
    ) -> i32;
    pub fn XAllocColor(display: Display, colormap: Colormap, color: *mut XColor) -> i32;
    pub fn XMoveResizeWindow(
        display: Display,
        window: Window,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
    ) -> i32;
    pub fn XResizeWindow(display: Display, window: Window, width: u32, height: u32) -> i32;
    pub fn XRaiseWindow(display: Display, window: Window) -> i32;
    pub fn XTranslateCoordinates(
        display: Display,
        src: Window,
        dest: Window,
        src_x: i32,
        src_y: i32,
        dest_x: *mut i32,
        dest_y: *mut i32,
        child: *mut Window,
    ) -> Bool;
    pub fn XGetImage(
        display: Display,
        drawable: Drawable,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
        plane_mask: u64,
        format: i32,
    ) -> *mut XImage;
    pub fn XFree(data: *mut c_void) -> i32;
    pub fn XChangeProperty(
        display: Display,
        window: Window,
        property: Atom,
        type_: Atom,
        format: i32,
        mode: i32,
        data: *const u8,
        elements: i32,
    ) -> i32;
    pub fn XLookupKeysym(event: *mut XKeyEvent, index: i32) -> KeySym;
    pub fn XSetInputFocus(display: Display, focus: Window, revert_to: i32, time: u64) -> i32;
    pub fn XQueryPointer(
        display: Display,
        window: Window,
        root_return: *mut Window,
        child_return: *mut Window,
        root_x: *mut i32,
        root_y: *mut i32,
        win_x: *mut i32,
        win_y: *mut i32,
        mask_return: *mut u32,
    ) -> Bool;
    pub fn XClearWindow(display: Display, window: Window) -> i32;
    pub fn XGetGeometry(
        display: Display,
        drawable: Drawable,
        root_return: *mut Window,
        x_return: *mut i32,
        y_return: *mut i32,
        width_return: *mut u32,
        height_return: *mut u32,
        border_width_return: *mut u32,
        depth_return: *mut u32,
    ) -> i32;
    pub fn XCreateImage(
        display: Display,
        visual: Visual,
        depth: u32,
        format: i32,
        offset: i32,
        data: *mut i8,
        width: u32,
        height: u32,
        bitmap_pad: i32,
        bytes_per_line: i32,
    ) -> *mut XImage;
    pub fn XPutImage(
        display: Display,
        drawable: Drawable,
        gc: Gc,
        image: *mut XImage,
        src_x: i32,
        src_y: i32,
        dest_x: i32,
        dest_y: i32,
        width: u32,
        height: u32,
    ) -> i32;
}

#[link(name = "c")]
unsafe extern "C" {
    fn malloc(size: usize) -> *mut c_void;
}

#[link(name = "Xext")]
unsafe extern "C" {
    pub fn XShapeCombineRectangles(
        display: Display,
        window: Window,
        dest_kind: i32,
        x_offset: i32,
        y_offset: i32,
        rectangles: *mut XRectangle,
        count: i32,
        operation: i32,
        ordering: i32,
    ) -> i32;
}
