use std::{collections::HashMap, ffi::c_void, path::Path, ptr};

use image::RgbImage;

use crate::{
    capture::{CaptureEvent, CaptureService, ScreenRegion},
    export::{SaveFormat, export_gif},
    frame::Frame,
    win32::*,
};

const MAIN_CLASS: &str = "RustyGifNativeMain";
const EDITOR_CLASS: &str = "RustyGifNativeEditor";
const SELECTION_CLASS: &str = "RustyGifNativeSelection";
const TIMER_POLL: usize = 1;

const ID_RECORD: usize = 100;
const ID_FRAME: usize = 101;
const ID_EDIT: usize = 102;
const ID_SAVE: usize = 103;
const ID_SAVE_MENU: usize = 104;
const ID_CLEAR: usize = 105;
const ID_RECORD_MENU: usize = 106;
const ID_FORMAT_BASE: usize = 200;
const ID_DELETE_ONE: usize = 300;
const ID_DELETE_EVEN: usize = 301;
const ID_DELETE_START: usize = 302;
const ID_DELETE_END: usize = 303;
const ID_NEW: usize = 400;
const ID_OPEN: usize = 401;
const ID_FPS_10: usize = 402;
const ID_FPS_16: usize = 403;
const ID_FPS_33: usize = 404;
const ID_DRAW_SELECTION: usize = 405;
const ID_CAPTURE_CURSOR: usize = 406;
const ID_FULL_SCREEN: usize = 407;

const CANVAS_KEY: Dword = 0x00FF_00FF;
const RIGHT_COLUMN: i32 = 110;
const CARD_WIDTH: i32 = 260;
const CARD_HEIGHT: i32 = 208;
const THUMB_WIDTH: u32 = 248;
const THUMB_HEIGHT: u32 = 160;

struct Buttons {
    record: Hwnd,
    record_menu: Hwnd,
    frame: Hwnd,
    edit: Hwnd,
    save: Hwnd,
    save_menu: Hwnd,
    clear: Hwnd,
}

struct EditorThumb {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
    percent: f32,
}

struct App {
    hwnd: Hwnd,
    instance: Hinstance,
    buttons: Buttons,
    stats: Hwnd,
    status: Hwnd,
    capture: CaptureService,
    frames: Vec<Frame>,
    selected: Option<usize>,
    next_id: u64,
    recording: bool,
    save_format: SaveFormat,
    editor: Option<Hwnd>,
    editor_scroll: i32,
    editor_max_scroll: i32,
    editor_thumbs: HashMap<u64, EditorThumb>,
    context_frame: Option<usize>,
    canvas: Rect,
    sent_region: Option<ScreenRegion>,
    status_text: String,
    status_error: bool,
    fps: u32,
    capture_cursor: bool,
    manual_region: Option<ScreenRegion>,
    selection_window: Option<Hwnd>,
    selection_start: Option<Point>,
    selection_current: Option<Point>,
    full_screen: bool,
}

impl App {
    fn new(instance: Hinstance) -> Self {
        Self {
            hwnd: ptr::null_mut(),
            instance,
            buttons: Buttons {
                record: ptr::null_mut(),
                record_menu: ptr::null_mut(),
                frame: ptr::null_mut(),
                edit: ptr::null_mut(),
                save: ptr::null_mut(),
                save_menu: ptr::null_mut(),
                clear: ptr::null_mut(),
            },
            stats: ptr::null_mut(),
            status: ptr::null_mut(),
            capture: CaptureService::new(),
            frames: Vec::new(),
            selected: None,
            next_id: 1,
            recording: false,
            save_format: SaveFormat::Quantize,
            editor: None,
            editor_scroll: 0,
            editor_max_scroll: 0,
            editor_thumbs: HashMap::new(),
            context_frame: None,
            canvas: Rect::default(),
            sent_region: None,
            status_text: String::new(),
            status_error: false,
            fps: 10,
            capture_cursor: false,
            manual_region: None,
            selection_window: None,
            selection_start: None,
            selection_current: None,
            full_screen: false,
        }
    }

    fn create_controls(&mut self) {
        let width = 110;
        self.buttons.record = self.button(ID_RECORD, "Record", 0, 0, 82, 30);
        self.buttons.record_menu = self.button(ID_RECORD_MENU, "v", 0, 0, 26, 30);
        self.buttons.frame = self.button(ID_FRAME, "Frame", 0, 0, width, 28);
        self.buttons.edit = self.button(ID_EDIT, "Edit", 0, 0, width, 28);
        self.buttons.save = self.button(ID_SAVE, "Save", 0, 0, 82, 28);
        self.buttons.save_menu = self.button(ID_SAVE_MENU, "v", 0, 0, 26, 28);
        self.buttons.clear = self.button(ID_CLEAR, "Clear", 0, 0, width, 28);

        self.stats = self.static_text(0, 0, width, 44);
        self.status = self.static_text(0, 0, width, 44);
    }

    fn button(&self, id: usize, text: &str, x: i32, y: i32, width: i32, height: i32) -> Hwnd {
        let class = wide("BUTTON");
        let text = wide(text);
        unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                text.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_PUSHBUTTON,
                x,
                y,
                width,
                height,
                self.hwnd,
                id as Hmenu,
                self.instance,
                ptr::null_mut(),
            )
        }
    }

    fn static_text(&self, x: i32, y: i32, width: i32, height: i32) -> Hwnd {
        let class = wide("STATIC");
        unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                ptr::null(),
                WS_CHILD | WS_VISIBLE | SS_LEFT,
                x,
                y,
                width,
                height,
                self.hwnd,
                ptr::null_mut(),
                self.instance,
                ptr::null_mut(),
            )
        }
    }

    fn layout(&mut self) {
        if self.hwnd.is_null() || self.buttons.record.is_null() {
            return;
        }
        let mut client = Rect::default();
        unsafe {
            GetClientRect(self.hwnd, &mut client);
        }
        let scale = unsafe { GetDpiForWindow(self.hwnd) } as f32 / 96.0;
        let s = |value: i32| ((value as f32) * scale).round() as i32;

        let panel_left = (client.right - s(RIGHT_COLUMN)).max(s(80));
        let bottom_border = s(1).max(1);
        self.canvas = Rect {
            left: 0,
            top: 0,
            right: panel_left,
            bottom: (client.bottom - bottom_border).max(s(40)),
        };

        let x = panel_left + s(7);
        let width = s(96);
        unsafe {
            MoveWindow(self.buttons.record, x, s(6), s(70), s(26), 1);
            MoveWindow(self.buttons.record_menu, x + s(72), s(6), s(24), s(26), 1);
            MoveWindow(self.buttons.frame, x, s(36), width, s(24), 1);
            MoveWindow(self.buttons.edit, x, s(64), width, s(24), 1);
            MoveWindow(self.buttons.save, x, s(92), s(70), s(24), 1);
            MoveWindow(self.buttons.save_menu, x + s(72), s(92), s(24), s(24), 1);
            MoveWindow(self.buttons.clear, x, s(120), width, s(24), 1);
            MoveWindow(self.stats, x, s(150), width, s(36), 1);
            MoveWindow(
                self.status,
                x,
                s(190),
                width,
                (client.bottom - s(194)).max(s(20)),
                1,
            );
        }
        self.update_capture_region();
        self.update_window_region();
    }

    fn update_window_region(&self) {
        if self.hwnd.is_null() || self.canvas.width() <= 0 || self.canvas.height() <= 0 {
            return;
        }
        unsafe {
            let mut window_rect = Rect::default();
            if GetWindowRect(self.hwnd, &mut window_rect) == 0 {
                return;
            }
            let mut origin = Point::default();
            ClientToScreen(self.hwnd, &mut origin);

            let canvas_left = origin.x + self.canvas.left - window_rect.left;
            let canvas_top = origin.y + self.canvas.top - window_rect.top;
            let canvas_right = canvas_left + self.canvas.width();
            let canvas_bottom = canvas_top + self.canvas.height();

            let full = CreateRectRgn(0, 0, window_rect.width(), window_rect.height());
            let hole = CreateRectRgn(canvas_left, canvas_top, canvas_right, canvas_bottom);
            if full.is_null() || hole.is_null() {
                if !full.is_null() {
                    DeleteObject(full);
                }
                if !hole.is_null() {
                    DeleteObject(hole);
                }
                return;
            }
            CombineRgn(full, full, hole, RGN_DIFF);
            DeleteObject(hole);
            if SetWindowRgn(self.hwnd, full, 1) == 0 {
                DeleteObject(full);
            }
        }
    }

    fn set_status(&mut self, text: impl Into<String>, error: bool) {
        self.status_text = text.into();
        self.status_error = error;
        let text = wide(&self.status_text);
        unsafe {
            SetWindowTextW(self.status, text.as_ptr());
        }
    }

    fn refresh_controls(&mut self) {
        let stats = format!(
            "Frames: {}\nDuration: {}",
            self.frames.len(),
            format_duration(self.total_duration_cs())
        );
        let stats = wide(&stats);
        unsafe {
            SetWindowTextW(self.stats, stats.as_ptr());
            let record = wide(if self.recording { "Stop" } else { "Record" });
            SetWindowTextW(self.buttons.record, record.as_ptr());
            EnableWindow(self.buttons.edit, i32::from(!self.recording));
            EnableWindow(self.buttons.clear, i32::from(!self.frames.is_empty()));
            EnableWindow(self.buttons.save, i32::from(!self.frames.is_empty()));
        }
    }

    fn total_duration_cs(&self) -> u64 {
        self.frames.iter().map(|frame| frame.delay_cs as u64).sum()
    }

    fn update_capture_region(&mut self) {
        if let Some(region) = self.manual_region {
            self.set_capture_region(Some(region));
            return;
        }
        if self.canvas.width() <= 0 || self.canvas.height() <= 0 {
            self.set_capture_region(None);
            return;
        }
        let area = self.canvas;
        let mut point = Point {
            x: area.left,
            y: area.top,
        };
        unsafe {
            ClientToScreen(self.hwnd, &mut point);
        }
        let region = ScreenRegion {
            x: point.x,
            y: point.y,
            width: area.width() as u32,
            height: area.height() as u32,
        };
        self.set_capture_region(Some(region));
    }

    fn set_capture_region(&mut self, region: Option<ScreenRegion>) {
        if self.sent_region != region {
            self.capture.set_region(region);
            self.sent_region = region;
        }
    }

    fn poll_capture(&mut self) {
        while let Some(event) = self.capture.try_recv() {
            match event {
                CaptureEvent::Frame { image, delay_cs } => {
                    let image = image::DynamicImage::ImageRgba8(image).into_rgb8();
                    let id = self.next_id;
                    self.next_id += 1;
                    self.frames.push(Frame::new(id, image, delay_cs));
                    self.selected = Some(self.frames.len() - 1);
                    self.refresh_controls();
                    self.invalidate_editor();
                    self.set_status("Frame captured.", false);
                }
                CaptureEvent::Error(error) => {
                    self.recording = false;
                    self.refresh_controls();
                    self.set_status(error, true);
                }
            }
        }
    }

    fn toggle_recording(&mut self) {
        if self.recording {
            self.capture.stop();
            self.recording = false;
            self.set_status("Stopped.", false);
        } else {
            self.capture.start();
            self.recording = true;
            self.set_status("Recording...", false);
            if let Some(editor) = self.editor {
                unsafe {
                    DestroyWindow(editor);
                }
            }
        }
        self.refresh_controls();
    }

    fn grab_frame(&mut self) {
        self.capture.grab();
        self.set_status("Capturing frame...", false);
    }

    fn clear_frames(&mut self) {
        if self.recording {
            self.capture.stop();
            self.recording = false;
        }
        self.frames.clear();
        self.selected = None;
        self.editor_thumbs.clear();
        self.refresh_controls();
        self.invalidate_editor();
        self.set_status("Frames cleared.", false);
    }

    fn delete_frames(&mut self, action: FrameAction) {
        match action {
            FrameAction::One(index) => {
                if index < self.frames.len() {
                    self.frames.remove(index);
                }
            }
            FrameAction::Even => {
                let mut number = 0;
                self.frames.retain(|_| {
                    number += 1;
                    number % 2 == 1
                });
            }
            FrameAction::ToStart(index) => {
                self.frames.drain(0..(index + 1).min(self.frames.len()));
            }
            FrameAction::ToEnd(index) => {
                self.frames.truncate(index.min(self.frames.len()));
            }
        }
        self.editor_thumbs.clear();
        if self.frames.is_empty() {
            self.selected = None;
        } else {
            self.selected = Some(
                self.selected
                    .unwrap_or(0)
                    .min(self.frames.len().saturating_sub(1)),
            );
        }
        self.refresh_controls();
        if let Some(editor) = self.editor {
            self.update_editor_scroll(editor);
            unsafe {
                InvalidateRect(editor, ptr::null(), 1);
            }
        }
    }

    fn paint_main(&mut self, hwnd: Hwnd) {
        let mut paint: PaintStruct = unsafe { std::mem::zeroed() };
        unsafe {
            let hdc = BeginPaint(hwnd, &mut paint);
            let mut client = Rect::default();
            GetClientRect(hwnd, &mut client);
            FillRect(hdc, &client, GetSysColorBrush(COLOR_BTNFACE));
            let grip = Rect {
                left: 0,
                top: self.canvas.bottom,
                right: self.canvas.right,
                bottom: client.bottom,
            };
            let brush = CreateSolidBrush(rgb(45, 45, 45));
            FillRect(hdc, &grip, brush);
            DeleteObject(brush);
            EndPaint(hwnd, &paint);
        }
    }
    fn show_save_menu(&mut self) {
        unsafe {
            let menu = CreatePopupMenu();
            for (index, format) in SaveFormat::ALL.iter().enumerate() {
                let flags = MF_STRING
                    | if self.save_format == *format {
                        MF_CHECKED
                    } else {
                        0
                    };
                let text = wide(format.label());
                AppendMenuW(menu, flags, ID_FORMAT_BASE + index, text.as_ptr());
            }
            let mut point = Point::default();
            GetCursorPos(&mut point);
            let command = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_LEFTALIGN | TPM_TOPALIGN,
                point.x,
                point.y,
                0,
                self.hwnd,
                ptr::null(),
            );
            DestroyMenu(menu);
            if command >= 0 {
                let index = command as usize;
                if (ID_FORMAT_BASE..ID_FORMAT_BASE + SaveFormat::ALL.len()).contains(&index) {
                    self.save_format = SaveFormat::ALL[index - ID_FORMAT_BASE];
                }
            }
        }
    }

    fn show_record_menu(&mut self) {
        unsafe {
            let menu = CreatePopupMenu();
            append_menu(menu, MF_STRING, ID_NEW, "New\tCtrl+N");
            append_menu(menu, MF_STRING, ID_OPEN, "Open\tCtrl+O");
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
            append_menu(
                menu,
                MF_STRING | if self.fps == 10 { MF_CHECKED } else { 0 },
                ID_FPS_10,
                "10 FPS\tF1",
            );
            append_menu(
                menu,
                MF_STRING | if self.fps == 16 { MF_CHECKED } else { 0 },
                ID_FPS_16,
                "16 FPS\tF2",
            );
            append_menu(
                menu,
                MF_STRING | if self.fps == 33 { MF_CHECKED } else { 0 },
                ID_FPS_33,
                "33 FPS\tF3",
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
            append_menu(
                menu,
                MF_STRING
                    | if self.manual_region.is_some() || self.selection_window.is_some() {
                        MF_CHECKED
                    } else {
                        0
                    },
                ID_DRAW_SELECTION,
                "Draw Selection\tCtrl+D",
            );
            append_menu(
                menu,
                MF_STRING | if self.capture_cursor { MF_CHECKED } else { 0 },
                ID_CAPTURE_CURSOR,
                "Capture Cursor\tCtrl+C",
            );
            append_menu(
                menu,
                MF_STRING | if self.full_screen { MF_CHECKED } else { 0 },
                ID_FULL_SCREEN,
                "Full Screen\tCtrl+F",
            );
            let mut point = Point::default();
            GetCursorPos(&mut point);
            let command = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_LEFTALIGN | TPM_TOPALIGN,
                point.x,
                point.y,
                0,
                self.hwnd,
                ptr::null(),
            );
            DestroyMenu(menu);
            if command > 0 {
                self.handle_action(command as usize);
            }
        }
    }

    fn handle_action(&mut self, id: usize) {
        match id {
            ID_RECORD => self.toggle_recording(),
            ID_RECORD_MENU => self.show_record_menu(),
            ID_FRAME => self.grab_frame(),
            ID_EDIT => self.open_editor(),
            ID_SAVE => self.save_gif(),
            ID_SAVE_MENU => self.show_save_menu(),
            ID_CLEAR => self.clear_frames(),
            ID_NEW => {
                self.clear_frames();
                if let Some(window) = self.selection_window.take() {
                    unsafe {
                        DestroyWindow(window);
                    }
                }
                self.manual_region = None;
                self.update_capture_region();
                self.set_status("New recording.", false);
            }
            ID_OPEN => self.open_gif(),
            ID_FPS_10 => self.set_fps(10),
            ID_FPS_16 => self.set_fps(16),
            ID_FPS_33 => self.set_fps(33),
            ID_DRAW_SELECTION => self.toggle_draw_selection(),
            ID_CAPTURE_CURSOR => {
                self.capture_cursor = !self.capture_cursor;
                self.capture.set_cursor(self.capture_cursor);
                self.set_status(
                    if self.capture_cursor {
                        "Cursor capture on."
                    } else {
                        "Cursor capture off."
                    },
                    false,
                );
            }
            ID_FULL_SCREEN => {
                self.full_screen = !self.full_screen;
                unsafe {
                    ShowWindow(
                        self.hwnd,
                        if self.full_screen {
                            SW_MAXIMIZE
                        } else {
                            SW_RESTORE
                        },
                    );
                }
            }
            _ => {}
        }
    }

    fn set_fps(&mut self, fps: u32) {
        self.fps = fps;
        self.capture.set_fps(fps);
        self.set_status(format!("Capture rate set to {fps} FPS."), false);
    }

    fn toggle_draw_selection(&mut self) {
        if let Some(window) = self.selection_window.take() {
            unsafe {
                DestroyWindow(window);
            }
            return;
        }
        if self.manual_region.take().is_some() {
            self.update_capture_region();
            unsafe {
                InvalidateRect(self.hwnd, ptr::null(), 1);
            }
            self.set_status("Selection cleared.", false);
            return;
        }
        self.open_selection_window();
    }

    fn open_selection_window(&mut self) {
        unsafe {
            let x = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let y = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let width = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1);
            let height = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1);
            let class = wide(SELECTION_CLASS);
            let title = wide("Select capture area");
            let window = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST,
                class.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_VISIBLE,
                x,
                y,
                width,
                height,
                self.hwnd,
                ptr::null_mut(),
                self.instance,
                self as *mut App as *mut c_void,
            );
            if window.is_null() {
                self.set_status("Could not open the selection window.", true);
                return;
            }
            self.selection_window = Some(window);
            self.selection_start = None;
            self.selection_current = None;
            SetLayeredWindowAttributes(window, CANVAS_KEY, 90, LWA_COLORKEY | LWA_ALPHA);
            ShowWindow(window, SW_SHOW);
            SetFocus(window);
            UpdateWindow(window);
            self.set_status("Drag to select a screen area. Esc cancels.", false);
        }
    }

    fn paint_selection(&mut self, hwnd: Hwnd) {
        let mut paint: PaintStruct = unsafe { std::mem::zeroed() };
        unsafe {
            let hdc = BeginPaint(hwnd, &mut paint);
            let mut client = Rect::default();
            GetClientRect(hwnd, &mut client);
            let shade = CreateSolidBrush(rgb(0, 0, 0));
            FillRect(hdc, &client, shade);
            DeleteObject(shade);

            if let (Some(start), Some(current)) = (self.selection_start, self.selection_current) {
                let rect = Rect {
                    left: start.x.min(current.x).max(0),
                    top: start.y.min(current.y).max(0),
                    right: start.x.max(current.x).min(client.right),
                    bottom: start.y.max(current.y).min(client.bottom),
                };
                if rect.width() > 0 && rect.height() > 0 {
                    let clear = CreateSolidBrush(CANVAS_KEY);
                    FillRect(hdc, &rect, clear);
                    DeleteObject(clear);
                    FrameRect(hdc, &rect, GetSysColorBrush(COLOR_HIGHLIGHT));
                }
            }
            EndPaint(hwnd, &paint);
        }
    }

    fn finish_selection(&mut self, hwnd: Hwnd) {
        if let (Some(start), Some(current)) = (self.selection_start, self.selection_current) {
            let rect = Rect {
                left: start.x.min(current.x),
                top: start.y.min(current.y),
                right: start.x.max(current.x),
                bottom: start.y.max(current.y),
            };
            if rect.width() > 4 && rect.height() > 4 {
                let origin_x = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
                let origin_y = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
                self.manual_region = Some(ScreenRegion {
                    x: origin_x + rect.left,
                    y: origin_y + rect.top,
                    width: rect.width() as u32,
                    height: rect.height() as u32,
                });
                self.set_status(
                    format!(
                        "Capture area set to {} x {} at {}, {}.",
                        rect.width(),
                        rect.height(),
                        origin_x + rect.left,
                        origin_y + rect.top
                    ),
                    false,
                );
            }
        }
        self.selection_start = None;
        self.selection_current = None;
        unsafe {
            DestroyWindow(hwnd);
        }
    }
    fn save_gif(&mut self) {
        if self.frames.is_empty() {
            self.set_status("There are no frames to save.", true);
            return;
        }
        let Some(path) = save_dialog(self.hwnd) else {
            return;
        };
        match export_gif(&self.frames, Path::new(&path), self.save_format) {
            Ok(summary) => self.set_status(
                format!(
                    "Saved {} frames at {}x{} ({}, {} optimized) to {}",
                    summary.frames,
                    summary.width,
                    summary.height,
                    format_bytes(summary.bytes),
                    summary.optimized_frames,
                    summary.path.display()
                ),
                false,
            ),
            Err(error) => self.set_status(format!("Could not save GIF: {error:#}"), true),
        }
    }

    fn open_gif(&mut self) {
        let Some(path) = open_gif_dialog(self.hwnd) else {
            return;
        };
        match load_gif(&path) {
            Ok(frames) => {
                if self.recording {
                    self.capture.stop();
                    self.recording = false;
                }
                self.frames = frames;
                let mut next = self.next_id;
                for frame in &mut self.frames {
                    frame.id = next;
                    next += 1;
                }
                self.next_id = next;
                self.selected = self.frames.len().checked_sub(1);
                self.editor_thumbs.clear();
                self.refresh_controls();
                self.open_editor();
                if let Some(editor) = self.editor {
                    self.update_editor_scroll(editor);
                    unsafe {
                        InvalidateRect(editor, ptr::null(), 1);
                    }
                }
                self.set_status(format!("Opened {}.", path), false);
            }
            Err(error) => self.set_status(error, true),
        }
    }

    fn open_editor(&mut self) {
        if let Some(editor) = self.editor {
            unsafe {
                ShowWindow(editor, SW_SHOW);
                SetForegroundWindow(editor);
            }
            return;
        }
        let class = wide(EDITOR_CLASS);
        let title = wide("Frames");
        let editor = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_HSCROLL | WS_VISIBLE,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                900,
                360,
                self.hwnd,
                ptr::null_mut(),
                self.instance,
                self as *mut App as *mut c_void,
            )
        };
        if !editor.is_null() {
            self.editor = Some(editor);
            self.update_editor_scroll(editor);
            unsafe {
                ShowWindow(editor, SW_SHOW);
                UpdateWindow(editor);
            }
        }
    }

    fn invalidate_editor(&mut self) {
        if let Some(editor) = self.editor {
            unsafe {
                InvalidateRect(editor, ptr::null(), 1);
            }
        }
    }

    fn update_editor_scroll(&mut self, editor: Hwnd) {
        let mut client = Rect::default();
        unsafe {
            GetClientRect(editor, &mut client);
        }
        let scale = unsafe { GetDpiForWindow(editor) } as f32 / 96.0;
        let card_width = (CARD_WIDTH as f32 * scale) as i32;
        let content = self.frames.len() as i32 * card_width + (16.0 * scale) as i32;
        self.editor_max_scroll = (content - client.width()).max(0);
        self.editor_scroll = self.editor_scroll.clamp(0, self.editor_max_scroll);
        unsafe {
            SetScrollRange(editor, SB_HORZ, 0, self.editor_max_scroll, 1);
            SetScrollPos(editor, SB_HORZ, self.editor_scroll, 1);
        }
    }

    fn handle_editor_scroll(&mut self, hwnd: Hwnd, wparam: Wparam) {
        let code = (wparam & 0xffff) as u32;
        let position = self.editor_scroll;
        self.editor_scroll = match code {
            SB_LINELEFT => position - 40,
            SB_LINERIGHT => position + 40,
            SB_PAGELEFT => position - 300,
            SB_PAGERIGHT => position + 300,
            SB_THUMBTRACK | SB_THUMBPOSITION => ((wparam >> 16) & 0xffff) as i32,
            SB_LEFT => 0,
            SB_RIGHT => self.editor_max_scroll,
            _ => position,
        }
        .clamp(0, self.editor_max_scroll);
        unsafe {
            SetScrollPos(hwnd, SB_HORZ, self.editor_scroll, 1);
            InvalidateRect(hwnd, ptr::null(), 1);
        }
    }

    fn editor_index_at(&self, lparam: Lparam) -> Option<usize> {
        let scale = unsafe { GetDpiForWindow(self.hwnd) } as f32 / 96.0;
        let card_width = (CARD_WIDTH as f32 * scale) as i32;
        let margin = (8.0 * scale) as i32;
        let x = (lparam & 0xffff) as i16 as i32 + self.editor_scroll;
        if x < margin {
            return None;
        }
        let index = ((x - margin) / card_width) as usize;
        (index < self.frames.len()).then_some(index)
    }

    fn editor_left_click(&mut self, lparam: Lparam) {
        if let Some(index) = self.editor_index_at(lparam) {
            self.selected = Some(index);
            if let Some(editor) = self.editor {
                unsafe {
                    InvalidateRect(editor, ptr::null(), 1);
                }
            }
        }
    }

    fn editor_right_click(&mut self, hwnd: Hwnd, lparam: Lparam) {
        let Some(index) = self.editor_index_at(lparam) else {
            return;
        };
        self.selected = Some(index);
        self.context_frame = Some(index);
        unsafe {
            let menu = CreatePopupMenu();
            for (id, label) in [
                (ID_DELETE_ONE, "Delete this frame"),
                (ID_DELETE_EVEN, "Delete even-numbered frames"),
                (ID_DELETE_START, "Delete from here to start"),
                (ID_DELETE_END, "Delete from here to end"),
            ] {
                let text = wide(label);
                AppendMenuW(menu, MF_STRING, id, text.as_ptr());
            }
            let mut point = Point::default();
            GetCursorPos(&mut point);
            let command = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_LEFTALIGN | TPM_TOPALIGN,
                point.x,
                point.y,
                0,
                hwnd,
                ptr::null(),
            );
            DestroyMenu(menu);
            if command > 0 {
                let action = match command as usize {
                    ID_DELETE_ONE => Some(FrameAction::One(index)),
                    ID_DELETE_EVEN => Some(FrameAction::Even),
                    ID_DELETE_START => Some(FrameAction::ToStart(index)),
                    ID_DELETE_END => Some(FrameAction::ToEnd(index)),
                    _ => None,
                };
                if let Some(action) = action {
                    self.delete_frames(action);
                }
            }
        }
    }

    fn paint_editor(&mut self, hwnd: Hwnd) {
        let mut paint: PaintStruct = unsafe { std::mem::zeroed() };
        unsafe {
            let hdc = BeginPaint(hwnd, &mut paint);
            let mut client = Rect::default();
            GetClientRect(hwnd, &mut client);
            FillRect(hdc, &client, GetSysColorBrush(COLOR_WINDOW));
            SetBkMode(hdc, TRANSPARENT);
            let font = GetStockObject(DEFAULT_GUI_FONT);
            let old_font = SelectObject(hdc, font);
            let badge_brush = CreateSolidBrush(rgb(0, 0, 0));

            if self.frames.is_empty() {
                let mut rect = client;
                let text = wide("No frames.");
                SetTextColor(hdc, GetSysColor(COLOR_GRAYTEXT));
                DrawTextW(
                    hdc,
                    text.as_ptr(),
                    -1,
                    &mut rect,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );
            }

            for index in 0..self.frames.len() {
                let card_left = 8 + index as i32 * CARD_WIDTH - self.editor_scroll;
                if card_left + CARD_WIDTH < 0 || card_left > client.right {
                    continue;
                }
                let card = Rect {
                    left: card_left,
                    top: 8,
                    right: card_left + CARD_WIDTH - 8,
                    bottom: 8 + CARD_HEIGHT,
                };
                FillRect(hdc, &card, GetSysColorBrush(COLOR_WINDOW));
                let selected = self.selected == Some(index);
                let delay = self.frames[index].delay_cs;
                let thumb = ensure_editor_thumb(&mut self.editor_thumbs, &self.frames, index);

                let image_rect = Rect {
                    left: card.left + 4,
                    top: card.top + 4,
                    right: card.right - 4,
                    bottom: card.top + 4 + THUMB_HEIGHT as i32,
                };
                let info = BitmapInfo::bgra_top_down(thumb.width as i32, thumb.height as i32);
                StretchDIBits(
                    hdc,
                    image_rect.left,
                    image_rect.top,
                    image_rect.width(),
                    image_rect.height(),
                    0,
                    0,
                    thumb.width as i32,
                    thumb.height as i32,
                    thumb.pixels.as_ptr().cast(),
                    &info,
                    DIB_RGB_COLORS,
                    SRCCOPY,
                );

                let border = if selected {
                    GetSysColorBrush(COLOR_HIGHLIGHT)
                } else {
                    GetSysColorBrush(COLOR_WINDOWFRAME)
                };
                FrameRect(hdc, &card, border);

                let badge = if index == 0 {
                    "Full".to_owned()
                } else {
                    format!("Green {:.0}%", thumb.percent)
                };
                let mut badge_rect = Rect {
                    left: image_rect.right - 92,
                    top: image_rect.top + 4,
                    right: image_rect.right - 4,
                    bottom: image_rect.top + 24,
                };
                FillRect(hdc, &badge_rect, badge_brush);
                let badge = wide(&badge);
                SetTextColor(
                    hdc,
                    if index == 0 {
                        rgb(220, 220, 220)
                    } else {
                        rgb(120, 255, 140)
                    },
                );
                DrawTextW(
                    hdc,
                    badge.as_ptr(),
                    -1,
                    &mut badge_rect,
                    DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                );

                let mut label_rect = Rect {
                    left: card.left + 4,
                    top: card.bottom - 22,
                    right: card.right - 4,
                    bottom: card.bottom - 2,
                };
                let label = wide(&format!("Frame {}", index + 1));
                SetTextColor(hdc, GetSysColor(COLOR_WINDOWTEXT));
                DrawTextW(
                    hdc,
                    label.as_ptr(),
                    -1,
                    &mut label_rect,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE,
                );
                let delay = wide(&format!("{:.2}s", delay as f32 / 100.0));
                SetTextColor(hdc, GetSysColor(COLOR_GRAYTEXT));
                DrawTextW(
                    hdc,
                    delay.as_ptr(),
                    -1,
                    &mut label_rect,
                    DT_RIGHT | DT_VCENTER | DT_SINGLELINE,
                );
            }

            DeleteObject(badge_brush);
            SelectObject(hdc, old_font);
            EndPaint(hwnd, &paint);
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        if let Some(selection) = self.selection_window.take() {
            unsafe {
                DestroyWindow(selection);
            }
        }
        if let Some(editor) = self.editor.take() {
            unsafe {
                DestroyWindow(editor);
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum FrameAction {
    One(usize),
    Even,
    ToStart(usize),
    ToEnd(usize),
}

pub fn run() -> Result<(), String> {
    unsafe {
        if SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) == 0 {
            SetProcessDPIAware();
        }
        let instance = GetModuleHandleW(ptr::null());
        register_class(
            instance,
            MAIN_CLASS,
            main_proc,
            COLOR_BTNFACE + 1,
            IDC_ARROW,
        )?;
        register_class(
            instance,
            EDITOR_CLASS,
            editor_proc,
            COLOR_WINDOW + 1,
            IDC_ARROW,
        )?;
        register_class(instance, SELECTION_CLASS, selection_proc, 0, IDC_CROSS)?;

        let app = Box::new(App::new(instance));
        let app_ptr = Box::into_raw(app);
        let class = wide(MAIN_CLASS);
        let title = wide("Rusty GIF");
        let scale = GetDpiForSystem() as f32 / 96.0;
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST,
            class.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            (520.0 * scale) as i32,
            (340.0 * scale) as i32,
            ptr::null_mut(),
            ptr::null_mut(),
            instance,
            app_ptr.cast(),
        );
        if hwnd.is_null() {
            drop(Box::from_raw(app_ptr));
            return Err(format!(
                "Could not create the main window: {}",
                std::io::Error::last_os_error()
            ));
        }

        apply_modern_frame(hwnd);
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);

        let accelerators = [
            Accel {
                flags: FVIRTKEY | FCONTROL,
                key: 'N' as u16,
                command: ID_NEW as u16,
            },
            Accel {
                flags: FVIRTKEY | FCONTROL,
                key: 'O' as u16,
                command: ID_OPEN as u16,
            },
            Accel {
                flags: FVIRTKEY,
                key: VK_F1,
                command: ID_FPS_10 as u16,
            },
            Accel {
                flags: FVIRTKEY,
                key: VK_F1 + 1,
                command: ID_FPS_16 as u16,
            },
            Accel {
                flags: FVIRTKEY,
                key: VK_F1 + 2,
                command: ID_FPS_33 as u16,
            },
            Accel {
                flags: FVIRTKEY | FCONTROL,
                key: 'D' as u16,
                command: ID_DRAW_SELECTION as u16,
            },
            Accel {
                flags: FVIRTKEY | FCONTROL,
                key: 'C' as u16,
                command: ID_CAPTURE_CURSOR as u16,
            },
            Accel {
                flags: FVIRTKEY | FCONTROL,
                key: 'F' as u16,
                command: ID_FULL_SCREEN as u16,
            },
        ];
        let accelerator_table =
            CreateAcceleratorTableW(accelerators.as_ptr(), accelerators.len() as i32);

        let mut message: Msg = std::mem::zeroed();
        while GetMessageW(&mut message, ptr::null_mut(), 0, 0) > 0 {
            if TranslateAcceleratorW(hwnd, accelerator_table, &mut message) == 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        DestroyAcceleratorTable(accelerator_table);
    }
    Ok(())
}

fn apply_modern_frame(hwnd: Hwnd) {
    unsafe {
        let corner = DWMWCP_ROUND;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &corner as *const _ as *const c_void,
            std::mem::size_of::<Dword>() as Dword,
        );
        let dark = 0u32;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const _ as *const c_void,
            std::mem::size_of::<Dword>() as Dword,
        );
        let caption = GetSysColor(COLOR_BTNFACE);
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_CAPTION_COLOR,
            &caption as *const _ as *const c_void,
            std::mem::size_of::<Dword>() as Dword,
        );
        let text = GetSysColor(COLOR_BTNTEXT);
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_TEXT_COLOR,
            &text as *const _ as *const c_void,
            std::mem::size_of::<Dword>() as Dword,
        );
        let border = rgb(190, 190, 190);
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &border as *const _ as *const c_void,
            std::mem::size_of::<Dword>() as Dword,
        );
    }
}

fn register_class(
    instance: Hinstance,
    name: &str,
    proc: WndProc,
    background: i32,
    cursor: Lpcwstr,
) -> Result<(), String> {
    let class_name = wide(name);
    let class = WndClassW {
        style: 0,
        lpfnWndProc: Some(proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: instance,
        hIcon: ptr::null_mut(),
        hCursor: unsafe { LoadCursorW(ptr::null_mut(), cursor) },
        hbrBackground: background as Hbrush,
        lpszMenuName: ptr::null(),
        lpszClassName: class_name.as_ptr(),
    };
    if unsafe { RegisterClassW(&class) } == 0 {
        Err(format!(
            "Could not register window class {name}: {}",
            std::io::Error::last_os_error()
        ))
    } else {
        Ok(())
    }
}

unsafe fn app_from_hwnd(hwnd: Hwnd) -> Option<&'static mut App> {
    let pointer = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *mut App;
    if pointer.is_null() {
        None
    } else {
        Some(unsafe { &mut *pointer })
    }
}

unsafe extern "system" fn main_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: Wparam,
    lparam: Lparam,
) -> Lresult {
    match message {
        WM_NCCREATE => {
            let create = unsafe { &*(lparam as *const CreateStructW) };
            unsafe {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize);
            }
            unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
        }
        WM_CREATE => {
            let Some(app) = (unsafe { app_from_hwnd(hwnd) }) else {
                return -1;
            };
            app.hwnd = hwnd;
            app.create_controls();
            app.layout();
            app.refresh_controls();
            unsafe {
                SetTimer(hwnd, TIMER_POLL, 50, ptr::null_mut());
            }
            0
        }
        WM_MOVE | WM_SIZE => {
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                app.layout();
            }
            if message == WM_SIZE {
                if wparam == 0 || wparam == 2 {
                    unsafe {
                        SetForegroundWindow(hwnd);
                    }
                }
                unsafe {
                    InvalidateRect(hwnd, ptr::null(), 1);
                    UpdateWindow(hwnd);
                }
            }
            unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
        }
        WM_DPICHANGED => {
            let suggested = unsafe { &*(lparam as *const Rect) };
            unsafe {
                SetWindowPos(
                    hwnd,
                    ptr::null_mut(),
                    suggested.left,
                    suggested.top,
                    suggested.width(),
                    suggested.height(),
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                app.layout();
            }
            0
        }
        WM_TIMER => {
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                app.poll_capture();
            }
            0
        }
        WM_COMMAND => {
            let id = wparam & 0xffff;
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                app.handle_action(id);
            }
            0
        }
        WM_NCHITTEST => {
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                let mut point = point_from_lparam(lparam);
                unsafe {
                    ScreenToClient(hwnd, &mut point);
                }
                let mut client = Rect::default();
                unsafe {
                    GetClientRect(hwnd, &mut client);
                }
                let inside_canvas = point.x >= app.canvas.left
                    && point.x < app.canvas.right
                    && point.y >= app.canvas.top
                    && point.y < app.canvas.bottom;
                if point.x >= 0
                    && point.y >= 0
                    && point.x < app.canvas.right
                    && point.y < client.bottom
                    && !inside_canvas
                {
                    let scale = unsafe { GetDpiForWindow(hwnd) } as f32 / 96.0;
                    let edge = (8.0 * scale) as i32;
                    let left = point.x <= edge;
                    let right = point.x >= app.canvas.right - edge;
                    let top = point.y <= edge;
                    let bottom = point.y >= client.bottom - edge;
                    return match (left, right, top, bottom) {
                        (true, _, true, _) => HTTOPLEFT,
                        (_, true, true, _) => HTTOPRIGHT,
                        (true, _, _, true) => HTBOTTOMLEFT,
                        (_, true, _, true) => HTBOTTOMRIGHT,
                        (true, _, _, _) => HTLEFT,
                        (_, true, _, _) => HTRIGHT,
                        (_, _, true, _) => HTTOP,
                        (_, _, _, true) => HTBOTTOM,
                        _ => HTCAPTION,
                    };
                }
            }
            unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
        }
        WM_ERASEBKGND => {
            let hdc = wparam as Hdc;
            let mut client = Rect::default();
            unsafe {
                GetClientRect(hwnd, &mut client);
                FillRect(hdc, &client, GetSysColorBrush(COLOR_BTNFACE));
            }
            1
        }
        WM_PAINT => {
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                app.paint_main(hwnd);
            }
            0
        }
        WM_GETMINMAXINFO => {
            let info = unsafe { &mut *(lparam as *mut MinMaxInfo) };
            let scale = unsafe { GetDpiForWindow(hwnd) } as f32 / 96.0;
            info.ptMinTrackSize = Point {
                x: (360.0 * scale) as i32,
                y: (240.0 * scale) as i32,
            };
            0
        }
        WM_CLOSE => {
            unsafe {
                DestroyWindow(hwnd);
            }
            0
        }
        WM_DESTROY => {
            unsafe {
                KillTimer(hwnd, TIMER_POLL);
                let pointer = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App;
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                if !pointer.is_null() {
                    drop(Box::from_raw(pointer));
                }
                PostQuitMessage(0);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

unsafe extern "system" fn editor_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: Wparam,
    lparam: Lparam,
) -> Lresult {
    match message {
        WM_NCCREATE => {
            let create = unsafe { &*(lparam as *const CreateStructW) };
            unsafe {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize);
            }
            unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
        }
        WM_CREATE => {
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                app.editor = Some(hwnd);
                app.update_editor_scroll(hwnd);
            }
            0
        }
        WM_SIZE => {
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                app.update_editor_scroll(hwnd);
            }
            unsafe { InvalidateRect(hwnd, ptr::null(), 1) };
            0
        }
        WM_DPICHANGED => {
            let suggested = unsafe { &*(lparam as *const Rect) };
            unsafe {
                SetWindowPos(
                    hwnd,
                    ptr::null_mut(),
                    suggested.left,
                    suggested.top,
                    suggested.width(),
                    suggested.height(),
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            0
        }
        WM_PAINT => {
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                app.paint_editor(hwnd);
            }
            0
        }
        WM_HSCROLL => {
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                app.handle_editor_scroll(hwnd, wparam);
            }
            0
        }
        WM_LBUTTONDOWN => {
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                app.editor_left_click(lparam);
            }
            0
        }
        WM_RBUTTONUP => {
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                app.editor_right_click(hwnd, lparam);
            }
            0
        }
        WM_GETMINMAXINFO => {
            let info = unsafe { &mut *(lparam as *mut MinMaxInfo) };
            let scale = unsafe { GetDpiForWindow(hwnd) } as f32 / 96.0;
            info.ptMinTrackSize = Point {
                x: (420.0 * scale) as i32,
                y: (220.0 * scale) as i32,
            };
            0
        }
        WM_CLOSE => {
            unsafe {
                DestroyWindow(hwnd);
            }
            0
        }
        WM_DESTROY => {
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                app.editor = None;
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

unsafe extern "system" fn selection_proc(
    hwnd: Hwnd,
    message: Uint,
    wparam: Wparam,
    lparam: Lparam,
) -> Lresult {
    match message {
        WM_NCCREATE => {
            let create = unsafe { &*(lparam as *const CreateStructW) };
            unsafe {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize);
            }
            unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
        }
        WM_PAINT => {
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                app.paint_selection(hwnd);
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_LBUTTONDOWN => {
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                let point = point_from_lparam(lparam);
                app.selection_start = Some(point);
                app.selection_current = Some(point);
                unsafe {
                    InvalidateRect(hwnd, ptr::null(), 1);
                }
            }
            0
        }
        WM_MOUSEMOVE => {
            if wparam & 1 != 0
                && let Some(app) = unsafe { app_from_hwnd(hwnd) }
                && app.selection_start.is_some()
            {
                app.selection_current = Some(point_from_lparam(lparam));
                unsafe {
                    InvalidateRect(hwnd, ptr::null(), 1);
                }
            }
            0
        }
        WM_LBUTTONUP => {
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                app.selection_current = Some(point_from_lparam(lparam));
                app.finish_selection(hwnd);
            }
            0
        }
        WM_KEYDOWN if wparam == VK_ESCAPE => {
            unsafe {
                DestroyWindow(hwnd);
            }
            0
        }
        WM_CLOSE => {
            unsafe {
                DestroyWindow(hwnd);
            }
            0
        }
        WM_DESTROY => {
            if let Some(app) = unsafe { app_from_hwnd(hwnd) } {
                app.selection_window = None;
                app.selection_start = None;
                app.selection_current = None;
                app.update_capture_region();
                unsafe {
                    InvalidateRect(app.hwnd, ptr::null(), 1);
                }
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

fn ensure_editor_thumb<'a>(
    cache: &'a mut HashMap<u64, EditorThumb>,
    frames: &[Frame],
    index: usize,
) -> &'a EditorThumb {
    let frame = &frames[index];
    cache
        .entry(frame.id)
        .or_insert_with(|| make_editor_thumb(frames, index))
}

fn make_editor_thumb(frames: &[Frame], index: usize) -> EditorThumb {
    let frame = &frames[index];
    let thumbnail = image::imageops::thumbnail(&frame.image, THUMB_WIDTH, THUMB_HEIGHT);
    let percent = if index > 0 {
        unchanged_percent(&frame.image, &frames[index - 1].image)
    } else {
        100.0
    };

    let mut display = thumbnail.clone();
    if index > 0 {
        let mut previous =
            image::imageops::thumbnail(&frames[index - 1].image, THUMB_WIDTH, THUMB_HEIGHT);
        if previous.dimensions() != thumbnail.dimensions() {
            previous = image::imageops::resize(
                &frames[index - 1].image,
                thumbnail.width(),
                thumbnail.height(),
                image::imageops::FilterType::Nearest,
            );
        }
        for (pixel, previous_pixel) in display.pixels_mut().zip(previous.pixels()) {
            if pixel == previous_pixel {
                *pixel = image::Rgb([0, 255, 0]);
            }
        }
    }

    let mut pixels = Vec::with_capacity(display.width() as usize * display.height() as usize * 4);
    for pixel in display.pixels() {
        pixels.extend_from_slice(&[pixel[2], pixel[1], pixel[0], 255]);
    }

    EditorThumb {
        width: display.width(),
        height: display.height(),
        pixels,
        percent,
    }
}

fn unchanged_percent(current: &RgbImage, previous: &RgbImage) -> f32 {
    if current.dimensions() != previous.dimensions() {
        return 0.0;
    }
    let total = current.width() as u64 * current.height() as u64;
    if total == 0 {
        return 0.0;
    }
    let unchanged = current
        .pixels()
        .zip(previous.pixels())
        .filter(|(current, previous)| current == previous)
        .count() as u64;
    unchanged as f32 * 100.0 / total as f32
}

fn append_menu(menu: Hmenu, flags: Uint, id: usize, text: &str) {
    let text = wide(text);
    unsafe {
        AppendMenuW(menu, flags, id, text.as_ptr());
    }
}

fn point_from_lparam(lparam: Lparam) -> Point {
    Point {
        x: (lparam & 0xffff) as i16 as i32,
        y: ((lparam >> 16) & 0xffff) as i16 as i32,
    }
}

fn open_gif_dialog(owner: Hwnd) -> Option<String> {
    let filter_text = "GIF (*.gif)\0*.gif\0All files (*.*)\0*.*\0";
    let filter: Vec<u16> = filter_text
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut file_buffer = [0u16; 260];
    let default_extension = wide("gif");
    let title = wide("Open GIF");

    let mut dialog =
        OpenFileNameW::new(owner, file_buffer.as_mut_ptr(), file_buffer.len() as Dword);
    dialog.filter = filter.as_ptr();
    dialog.default_extension = default_extension.as_ptr();
    dialog.title = title.as_ptr();
    dialog.flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_HIDEREADONLY;

    if unsafe { GetOpenFileNameW(&mut dialog) } == 0 {
        return None;
    }
    let length = file_buffer
        .iter()
        .position(|character| *character == 0)
        .unwrap_or(file_buffer.len());
    Some(String::from_utf16_lossy(&file_buffer[..length]))
}

fn load_gif(path: &str) -> Result<Vec<Frame>, String> {
    use gif::{ColorOutput, DecodeOptions, DisposalMethod};
    use std::fs::File;

    let file = File::open(path).map_err(|error| format!("Could not open {path}: {error}"))?;
    let mut options = DecodeOptions::new();
    options.set_color_output(ColorOutput::RGBA);
    let mut decoder = options
        .read_info(file)
        .map_err(|error| format!("Could not read GIF: {error}"))?;
    let width = decoder.width() as usize;
    let height = decoder.height() as usize;
    if width == 0 || height == 0 {
        return Err("The GIF has no pixels.".to_owned());
    }

    let mut canvas = vec![0u8; width * height * 4];
    let mut frames = Vec::new();
    let mut id = 1u64;

    while let Some(gif_frame) = decoder
        .read_next_frame()
        .map_err(|error| format!("Could not decode GIF frame: {error}"))?
    {
        let saved = if gif_frame.dispose == DisposalMethod::Previous {
            Some(canvas.clone())
        } else {
            None
        };

        let frame_width = gif_frame.width as usize;
        let frame_height = gif_frame.height as usize;
        for y in 0..frame_height {
            for x in 0..frame_width {
                let source = (y * frame_width + x) * 4;
                if gif_frame.buffer[source + 3] == 0 {
                    continue;
                }
                let dest_x = gif_frame.left as usize + x;
                let dest_y = gif_frame.top as usize + y;
                if dest_x >= width || dest_y >= height {
                    continue;
                }
                let dest = (dest_y * width + dest_x) * 4;
                canvas[dest..dest + 4].copy_from_slice(&gif_frame.buffer[source..source + 4]);
            }
        }

        let mut rgb = Vec::with_capacity(width * height * 3);
        for pixel in canvas.as_chunks::<4>().0 {
            if pixel[3] == 0 {
                rgb.extend_from_slice(&[0, 0, 0]);
            } else {
                rgb.extend_from_slice(&pixel[..3]);
            }
        }
        let image = RgbImage::from_raw(width as u32, height as u32, rgb)
            .ok_or_else(|| "Could not build a GIF frame.".to_owned())?;
        frames.push(Frame::new(id, image, gif_frame.delay.max(2)));
        id += 1;

        match gif_frame.dispose {
            DisposalMethod::Background => {
                for y in 0..frame_height {
                    for x in 0..frame_width {
                        let dest_x = gif_frame.left as usize + x;
                        let dest_y = gif_frame.top as usize + y;
                        if dest_x >= width || dest_y >= height {
                            continue;
                        }
                        let dest = (dest_y * width + dest_x) * 4;
                        canvas[dest..dest + 4].fill(0);
                    }
                }
            }
            DisposalMethod::Previous => {
                if let Some(saved) = saved {
                    canvas = saved;
                }
            }
            _ => {}
        }
    }

    if frames.is_empty() {
        Err("The GIF contains no frames.".to_owned())
    } else {
        Ok(frames)
    }
}

fn save_dialog(owner: Hwnd) -> Option<String> {
    let filter_text = "GIF (*.gif)\0*.gif\0All files (*.*)\0*.*\0";
    let filter: Vec<u16> = filter_text
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let mut file_buffer = [0u16; 260];
    let default_name = default_gif_name();
    for (target, source) in file_buffer.iter_mut().zip(default_name.encode_utf16()) {
        *target = source;
    }
    let default_extension = wide("gif");
    let title = wide("Save GIF");

    let mut dialog =
        OpenFileNameW::new(owner, file_buffer.as_mut_ptr(), file_buffer.len() as Dword);
    dialog.filter = filter.as_ptr();
    dialog.default_extension = default_extension.as_ptr();
    dialog.title = title.as_ptr();
    dialog.flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_HIDEREADONLY;

    if unsafe { GetSaveFileNameW(&mut dialog) } == 0 {
        return None;
    }
    let length = file_buffer
        .iter()
        .position(|character| *character == 0)
        .unwrap_or(file_buffer.len());
    Some(String::from_utf16_lossy(&file_buffer[..length]))
}

fn default_gif_name() -> String {
    let mut time = SystemTime::default();
    unsafe {
        GetLocalTime(&mut time);
    }
    gif_filename(time.year, time.month, time.day, time.hour, time.minute)
}

fn gif_filename(year: u16, month: u16, day: u16, hour: u16, minute: u16) -> String {
    format!("GIF_{year:04}-{month:02}-{day:02}_{hour:02}{minute:02}.gif")
}

fn format_duration(centiseconds: u64) -> String {
    let seconds = centiseconds as f32 / 100.0;
    if seconds < 60.0 {
        format!("{seconds:.1}s")
    } else {
        format!("{}:{:04.1}", (seconds / 60.0) as u64, seconds % 60.0)
    }
}

fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn names_gifs_with_a_timestamp() {
        assert_eq!(gif_filename(2026, 12, 13, 9, 5), "GIF_2026-12-13_0905.gif");
    }

    #[test]
    fn can_open_a_generated_gif() {
        let frames = (0..3u8)
            .map(|index| {
                Frame::new(
                    index as u64,
                    RgbImage::from_pixel(24, 16, Rgb([index * 40, 20, 200])),
                    7,
                )
            })
            .collect::<Vec<_>>();
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("gifcam-open-test-{stamp}.gif"));
        export_gif(&frames, &path, SaveFormat::Quantize).unwrap();
        let loaded = load_gif(path.to_str().unwrap()).unwrap();
        assert_eq!(loaded.len(), frames.len());
        assert_eq!(loaded[0].image.dimensions(), (24, 16));
        let _ = std::fs::remove_file(path);
    }
}
