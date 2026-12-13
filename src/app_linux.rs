use std::{ffi::CString, path::Path, process::Command, time::Duration};

use image::RgbImage;

use crate::{
    capture::{CaptureEvent, CaptureService, ScreenRegion},
    export::{SaveFormat, export_gif},
    frame::Frame,
    x11::*,
};

const MAIN_TITLE: &str = "Rusty GIF";
const EDITOR_TITLE: &str = "Frames";
const PANEL_WIDTH: i32 = 116;
const CARD_WIDTH: i32 = 260;
const CARD_HEIGHT: i32 = 208;
const THUMB_WIDTH: u32 = 248;
const THUMB_HEIGHT: u32 = 160;

const ID_RECORD: u32 = 100;
const ID_RECORD_MENU: u32 = 106;
const ID_FRAME: u32 = 101;
const ID_EDIT: u32 = 102;
const ID_SAVE: u32 = 103;
const ID_SAVE_MENU: u32 = 104;
const ID_CLEAR: u32 = 105;

const ID_FORMAT_BASE: u32 = 200;
const ID_DELETE_ONE: u32 = 300;
const ID_DELETE_EVEN: u32 = 301;
const ID_DELETE_START: u32 = 302;
const ID_DELETE_END: u32 = 303;

const ID_NEW: u32 = 400;
const ID_OPEN: u32 = 401;
const ID_FPS_10: u32 = 402;
const ID_FPS_16: u32 = 403;
const ID_FPS_33: u32 = 404;
const ID_DRAW_SELECTION: u32 = 405;
const ID_CAPTURE_CURSOR: u32 = 406;
const ID_FULL_SCREEN: u32 = 407;

#[derive(Clone, Copy, Debug, Default)]
struct Area {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Area {
    fn right(self) -> i32 {
        self.x + self.w
    }

    fn bottom(self) -> i32 {
        self.y + self.h
    }

    fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }
}

#[derive(Clone, Copy)]
struct Colors {
    panel: u64,
    button: u64,
    border: u64,
    text: u64,
    weak: u64,
    dark: u64,
    accent: u64,
    green: u64,
    menu: u64,
    highlight: u64,
}

impl Colors {
    fn new(display: Display, screen: i32) -> Self {
        Self {
            panel: color(display, screen, "#f0f0f0"),
            button: color(display, screen, "#fafafa"),
            border: color(display, screen, "#707070"),
            text: color(display, screen, "#202020"),
            weak: color(display, screen, "#808080"),
            dark: color(display, screen, "#2d2d2d"),
            accent: color(display, screen, "#0078d4"),
            green: color(display, screen, "#00a000"),
            menu: color(display, screen, "#ffffff"),
            highlight: color(display, screen, "#0078d4"),
        }
    }
}

struct Button {
    area: Area,
    label: String,
    command: u32,
    enabled: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MenuOwner {
    Main,
    Editor,
}

struct MenuItem {
    label: String,
    command: u32,
    checked: bool,
    separator: bool,
}

struct Menu {
    owner: MenuOwner,
    x: i32,
    y: i32,
    width: i32,
    item_height: i32,
    items: Vec<MenuItem>,
}

impl Menu {
    fn height(&self) -> i32 {
        self.items.len() as i32 * self.item_height + 8
    }

    fn area(&self) -> Area {
        Area {
            x: self.x,
            y: self.y,
            w: self.width,
            h: self.height(),
        }
    }
}

struct Editor {
    window: Window,
    width: i32,
    height: i32,
    scroll: i32,
    max_scroll: i32,
    context: Option<Menu>,
    dirty: bool,
}

struct App {
    display: Display,
    root: Window,
    window: Window,
    gc: Gc,
    colors: Colors,
    wm_delete: Atom,
    width: i32,
    height: i32,
    canvas: Area,
    buttons: Vec<Button>,
    frames: Vec<Frame>,
    selected: Option<usize>,
    next_id: u64,
    recording: bool,
    save_format: SaveFormat,
    fps: u32,
    capture_cursor: bool,
    full_screen: bool,
    normal_geometry: Option<(i32, i32, i32, i32)>,
    capture: CaptureService,
    sent_region: Option<ScreenRegion>,
    status: String,
    status_error: bool,
    menu: Option<Menu>,
    editor: Option<Editor>,
    dirty: bool,
    quit: bool,
}

pub fn run() -> Result<(), String> {
    unsafe {
        let display = XOpenDisplay(std::ptr::null());
        if display.is_null() {
            return Err("Could not open the X11 display.".to_owned());
        }
        let screen = XDefaultScreen(display);
        let root = XRootWindow(display, screen);
        let colors = Colors::new(display, screen);

        let window = XCreateSimpleWindow(
            display,
            root,
            40,
            40,
            560,
            380,
            0,
            colors.border,
            colors.panel,
        );
        if window == 0 {
            XCloseDisplay(display);
            return Err("Could not create the X11 window.".to_owned());
        }
        let title = CString::new(MAIN_TITLE).unwrap();
        XStoreName(display, window, title.as_ptr());

        let delete_name = CString::new("WM_DELETE_WINDOW").unwrap();
        let mut wm_delete = XInternAtom(display, delete_name.as_ptr(), 0);
        XSetWMProtocols(display, window, &mut wm_delete, 1);
        set_above(display, window);

        XSelectInput(
            display,
            window,
            KEY_PRESS_MASK
                | BUTTON_PRESS_MASK
                | BUTTON_RELEASE_MASK
                | POINTER_MOTION_MASK
                | EXPOSURE_MASK
                | STRUCTURE_NOTIFY_MASK
                | FOCUS_CHANGE_MASK,
        );

        let gc = XCreateGC(display, window, 0, std::ptr::null_mut());
        let font_name = CString::new("fixed").unwrap();
        let font = XLoadFont(display, font_name.as_ptr());
        if font != 0 {
            XSetFont(display, gc, font);
        }

        let mut app = App {
            display,
            root,
            window,
            gc,
            colors,
            wm_delete,
            width: 560,
            height: 380,
            canvas: Area::default(),
            buttons: Vec::new(),
            frames: Vec::new(),
            selected: None,
            next_id: 1,
            recording: false,
            save_format: SaveFormat::Quantize,
            fps: 10,
            capture_cursor: false,
            full_screen: false,
            normal_geometry: None,
            capture: CaptureService::new(),
            sent_region: None,
            status: "Ready.".to_owned(),
            status_error: false,
            menu: None,
            editor: None,
            dirty: true,
            quit: false,
        };
        app.layout();
        app.apply_shape();
        XMapWindow(display, window);
        XFlush(display);

        while !app.quit {
            while XPending(display) > 0 {
                let mut event: XEvent = std::mem::zeroed();
                XNextEvent(display, &mut event);
                app.handle_event(&event);
            }
            app.poll_capture();
            if app.recording {
                app.update_capture_region();
                app.dirty = true;
            }
            if app.dirty {
                app.draw();
                app.dirty = false;
            }
            std::thread::sleep(Duration::from_millis(5));
        }

        if let Some(editor) = app.editor.take() {
            XDestroyWindow(display, editor.window);
        }
        XFreeGC(display, gc);
        XDestroyWindow(display, window);
        XCloseDisplay(display);
    }
    Ok(())
}

fn set_above(display: Display, window: Window) {
    unsafe {
        let state_name = CString::new("_NET_WM_STATE").unwrap();
        let above_name = CString::new("_NET_WM_STATE_ABOVE").unwrap();
        let state = XInternAtom(display, state_name.as_ptr(), 0);
        let above = XInternAtom(display, above_name.as_ptr(), 0);
        XChangeProperty(
            display,
            window,
            state,
            XA_ATOM,
            32,
            PROP_MODE_REPLACE,
            &above as *const Atom as *const u8,
            1,
        );
    }
}

impl App {
    fn layout(&mut self) {
        let panel_left = (self.width - PANEL_WIDTH).max(80);
        let grip = 2;
        self.canvas = Area {
            x: 0,
            y: 0,
            w: panel_left,
            h: (self.height - grip).max(40),
        };

        let x = panel_left + 7;
        let width = 96;
        let mut buttons = Vec::new();
        let record_label = if self.recording { "Stop" } else { "Record" };
        buttons.push(Button {
            area: Area {
                x,
                y: 6,
                w: 70,
                h: 26,
            },
            label: record_label.to_owned(),
            command: ID_RECORD,
            enabled: true,
        });
        buttons.push(Button {
            area: Area {
                x: x + 72,
                y: 6,
                w: 24,
                h: 26,
            },
            label: "v".to_owned(),
            command: ID_RECORD_MENU,
            enabled: true,
        });
        buttons.push(Button {
            area: Area {
                x,
                y: 36,
                w: width,
                h: 24,
            },
            label: "Frame".to_owned(),
            command: ID_FRAME,
            enabled: true,
        });
        buttons.push(Button {
            area: Area {
                x,
                y: 64,
                w: width,
                h: 24,
            },
            label: "Edit".to_owned(),
            command: ID_EDIT,
            enabled: !self.recording,
        });
        buttons.push(Button {
            area: Area {
                x,
                y: 92,
                w: 70,
                h: 24,
            },
            label: "Save".to_owned(),
            command: ID_SAVE,
            enabled: !self.frames.is_empty(),
        });
        buttons.push(Button {
            area: Area {
                x: x + 72,
                y: 92,
                w: 24,
                h: 24,
            },
            label: "v".to_owned(),
            command: ID_SAVE_MENU,
            enabled: true,
        });
        buttons.push(Button {
            area: Area {
                x,
                y: 120,
                w: width,
                h: 24,
            },
            label: "Clear".to_owned(),
            command: ID_CLEAR,
            enabled: !self.frames.is_empty(),
        });
        self.buttons = buttons;
    }

    fn apply_shape(&self) {
        unsafe {
            let panel_left = self.canvas.right();
            let mut rectangles = [
                XRectangle {
                    x: panel_left as i16,
                    y: 0,
                    width: (self.width - panel_left) as u16,
                    height: self.height as u16,
                },
                XRectangle {
                    x: 0,
                    y: self.canvas.bottom() as i16,
                    width: panel_left as u16,
                    height: (self.height - self.canvas.bottom()) as u16,
                },
            ];
            XShapeCombineRectangles(
                self.display,
                self.window,
                SHAPE_BOUNDING,
                0,
                0,
                rectangles.as_mut_ptr(),
                rectangles.len() as i32,
                SHAPE_SET,
                SHAPE_UNSORTED,
            );
        }
    }

    fn update_capture_region(&mut self) {
        let mut root_x = 0;
        let mut root_y = 0;
        let mut child = 0;
        unsafe {
            if XTranslateCoordinates(
                self.display,
                self.window,
                self.root,
                self.canvas.x,
                self.canvas.y,
                &mut root_x,
                &mut root_y,
                &mut child,
            ) == 0
            {
                return;
            }
        }
        let region = ScreenRegion {
            x: root_x,
            y: root_y,
            width: self.canvas.w as u32,
            height: self.canvas.h as u32,
        };
        if self.sent_region != Some(region) {
            self.capture.set_region(Some(region));
            self.sent_region = Some(region);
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
                    self.layout();
                    self.dirty = true;
                    if let Some(editor) = &mut self.editor {
                        editor.dirty = true;
                        update_editor_scroll(editor, self.frames.len());
                    }
                    self.set_status("Frame captured.", false);
                }
                CaptureEvent::Error(error) => {
                    self.recording = false;
                    self.layout();
                    self.set_status(error, true);
                }
            }
        }
    }

    fn handle_event(&mut self, event: &XEvent) {
        let kind = event_kind(event);
        if self
            .editor
            .as_ref()
            .is_some_and(|editor| editor.window == as_any_window(event))
        {
            self.handle_editor_event(event, kind);
            return;
        }

        match kind {
            EXPOSE => {
                self.dirty = true;
            }
            CONFIGURE_NOTIFY => {
                let configure = as_configure(event);
                self.width = configure.width;
                self.height = configure.height;
                self.layout();
                self.apply_shape();
                self.update_capture_region();
                self.dirty = true;
            }
            BUTTON_PRESS => {
                let button = as_button(event);
                if button.button == BUTTON1 {
                    if self.handle_menu_click(MenuOwner::Main, button.x, button.y) {
                        self.dirty = true;
                        return;
                    }
                    if let Some(command) = self
                        .buttons
                        .iter()
                        .find(|item| item.enabled && item.area.contains(button.x, button.y))
                        .map(|item| item.command)
                    {
                        self.handle_command(command);
                        self.dirty = true;
                    }
                }
            }
            KEY_PRESS => {
                self.handle_key(event);
                self.dirty = true;
            }
            CLIENT_MESSAGE => {
                let client = as_client(event);
                if client.message_type == self.wm_delete {
                    self.quit = true;
                }
            }
            DESTROY_NOTIFY => {
                self.quit = true;
            }
            _ => {}
        }
    }

    fn handle_editor_event(&mut self, event: &XEvent, kind: i32) {
        match kind {
            EXPOSE => {
                if let Some(editor) = &mut self.editor {
                    editor.dirty = true;
                }
            }
            CONFIGURE_NOTIFY => {
                let configure = as_configure(event);
                if let Some(editor) = &mut self.editor {
                    editor.width = configure.width;
                    editor.height = configure.height;
                    update_editor_scroll(editor, self.frames.len());
                    editor.dirty = true;
                }
            }
            BUTTON_PRESS => {
                let button = as_button(event);
                if button.button == BUTTON1 {
                    let command = self
                        .editor
                        .as_mut()
                        .and_then(|editor| editor.handle_menu_click(button.x, button.y));
                    if let Some(command) = command {
                        self.handle_command(command);
                    } else if let Some(index) = self
                        .editor
                        .as_ref()
                        .and_then(|editor| editor_index_at(editor, button.x))
                    {
                        self.selected = Some(index);
                        if let Some(editor) = &mut self.editor {
                            editor.dirty = true;
                        }
                    }
                } else if button.button == BUTTON3 {
                    let index = self
                        .editor
                        .as_ref()
                        .and_then(|editor| editor_index_at(editor, button.x));
                    if let Some(index) = index {
                        self.selected = Some(index);
                        if let Some(editor) = &mut self.editor {
                            editor.context = Some(editor_context_menu(
                                button.x,
                                button.y,
                                editor.width,
                                editor.height,
                            ));
                            editor.dirty = true;
                        }
                    }
                } else if (button.button == BUTTON4 || button.button == BUTTON5)
                    && let Some(editor) = &mut self.editor
                {
                    let delta = if button.button == BUTTON4 { -60 } else { 60 };
                    editor.scroll = (editor.scroll + delta).clamp(0, editor.max_scroll);
                    editor.dirty = true;
                }
            }
            KEY_PRESS => {
                let key = as_key(event);
                let keysym = unsafe { XLookupKeysym(key as *const _ as *mut _, 0) };
                match keysym {
                    XK_ESCAPE => {
                        if let Some(editor) = &mut self.editor
                            && editor.context.is_some()
                        {
                            editor.context = None;
                            editor.dirty = true;
                        }
                    }
                    XK_LEFT => {
                        if let Some(editor) = &mut self.editor {
                            editor.scroll = (editor.scroll - 60).clamp(0, editor.max_scroll);
                            editor.dirty = true;
                        }
                    }
                    XK_RIGHT => {
                        if let Some(editor) = &mut self.editor {
                            editor.scroll = (editor.scroll + 60).clamp(0, editor.max_scroll);
                            editor.dirty = true;
                        }
                    }
                    XK_DELETE => {
                        if let Some(index) = self.selected {
                            self.delete_frames(FrameAction::One(index));
                        }
                    }
                    _ => {}
                }
            }
            CLIENT_MESSAGE => {
                let client = as_client(event);
                if client.message_type == self.wm_delete
                    && let Some(editor) = self.editor.take()
                {
                    unsafe {
                        XDestroyWindow(self.display, editor.window);
                    }
                }
            }
            DESTROY_NOTIFY => {
                self.editor = None;
            }
            _ => {}
        }
    }
    fn handle_key(&mut self, event: &XEvent) {
        let key = as_key(event);
        let keysym = unsafe { XLookupKeysym(key as *const _ as *mut _, 0) };
        let control = key.state & CONTROL_MASK != 0;
        match keysym {
            XK_F1 => self.handle_command(ID_FPS_10),
            XK_F2 => self.handle_command(ID_FPS_16),
            XK_F3 => self.handle_command(ID_FPS_33),
            0x006e if control => self.handle_command(ID_NEW),
            0x006f if control => self.handle_command(ID_OPEN),
            0x0064 if control => self.handle_command(ID_DRAW_SELECTION),
            0x0063 if control => self.handle_command(ID_CAPTURE_CURSOR),
            0x0066 if control => self.handle_command(ID_FULL_SCREEN),
            XK_ESCAPE if self.menu.is_some() => {
                self.menu = None;
            }
            _ => {}
        }
    }

    fn handle_command(&mut self, command: u32) {
        match command {
            ID_RECORD => self.toggle_recording(),
            ID_RECORD_MENU => self.open_record_menu(),
            ID_FRAME => self.grab_frame(),
            ID_EDIT => self.open_editor(),
            ID_SAVE => self.save_gif(),
            ID_SAVE_MENU => self.open_save_menu(),
            ID_CLEAR => self.clear_frames(),
            ID_NEW => {
                self.clear_frames();
                self.set_status("New recording.", false);
            }
            ID_OPEN => self.open_gif(),
            ID_FPS_10 => self.set_fps(10),
            ID_FPS_16 => self.set_fps(16),
            ID_FPS_33 => self.set_fps(33),
            ID_DRAW_SELECTION => {
                self.set_status("Draw Selection is not available on X11 yet.", true);
            }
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
            ID_FULL_SCREEN => self.toggle_full_screen(),
            ID_DELETE_ONE => {
                if let Some(index) = self.selected {
                    self.delete_frames(FrameAction::One(index));
                }
            }
            ID_DELETE_EVEN => self.delete_frames(FrameAction::Even),
            ID_DELETE_START => {
                if let Some(index) = self.selected {
                    self.delete_frames(FrameAction::ToStart(index));
                }
            }
            ID_DELETE_END => {
                if let Some(index) = self.selected {
                    self.delete_frames(FrameAction::ToEnd(index));
                }
            }
            _ if (ID_FORMAT_BASE..ID_FORMAT_BASE + SaveFormat::ALL.len() as u32)
                .contains(&command) =>
            {
                self.save_format = SaveFormat::ALL[(command - ID_FORMAT_BASE) as usize];
                self.set_status(format!("Save format: {}", self.save_format.label()), false);
            }
            _ => {}
        }
        self.layout();
        self.dirty = true;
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
            if let Some(editor) = self.editor.take() {
                unsafe {
                    XDestroyWindow(self.display, editor.window);
                }
            }
        }
        self.layout();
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
        if let Some(editor) = &mut self.editor {
            update_editor_scroll(editor, 0);
            editor.dirty = true;
        }
        self.layout();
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
        if self.frames.is_empty() {
            self.selected = None;
        } else {
            self.selected = Some(
                self.selected
                    .unwrap_or(0)
                    .min(self.frames.len().saturating_sub(1)),
            );
        }
        if let Some(editor) = &mut self.editor {
            update_editor_scroll(editor, self.frames.len());
            editor.dirty = true;
        }
        self.layout();
    }

    fn set_fps(&mut self, fps: u32) {
        self.fps = fps;
        self.capture.set_fps(fps);
        self.set_status(format!("Capture rate set to {fps} FPS."), false);
    }

    fn toggle_full_screen(&mut self) {
        unsafe {
            let mut root_return = 0;
            let mut x = 0;
            let mut y = 0;
            let mut width = 0;
            let mut height = 0;
            let mut border = 0;
            let mut depth = 0;
            XGetGeometry(
                self.display,
                self.window,
                &mut root_return,
                &mut x,
                &mut y,
                &mut width,
                &mut height,
                &mut border,
                &mut depth,
            );
            let mut child = 0;
            XTranslateCoordinates(
                self.display,
                self.window,
                self.root,
                0,
                0,
                &mut x,
                &mut y,
                &mut child,
            );

            if self.full_screen {
                if let Some((nx, ny, nw, nh)) = self.normal_geometry {
                    XMoveResizeWindow(self.display, self.window, nx, ny, nw as u32, nh as u32);
                }
                self.full_screen = false;
            } else {
                self.normal_geometry = Some((x, y, width as i32, height as i32));
                let mut root_width = 0;
                let mut root_height = 0;
                XGetGeometry(
                    self.display,
                    self.root,
                    &mut root_return,
                    &mut x,
                    &mut y,
                    &mut root_width,
                    &mut root_height,
                    &mut border,
                    &mut depth,
                );
                XMoveResizeWindow(self.display, self.window, 0, 0, root_width, root_height);
                self.full_screen = true;
            }
            XFlush(self.display);
        }
    }

    fn open_save_menu(&mut self) {
        let Some(button) = self
            .buttons
            .iter()
            .find(|item| item.command == ID_SAVE_MENU)
        else {
            return;
        };
        let items = SaveFormat::ALL
            .iter()
            .enumerate()
            .map(|(index, format)| MenuItem {
                label: format.label().to_owned(),
                command: ID_FORMAT_BASE + index as u32,
                checked: self.save_format == *format,
                separator: false,
            })
            .collect();
        let mut menu = Menu {
            owner: MenuOwner::Main,
            x: button.area.x - 90,
            y: button.area.bottom() + 2,
            width: 150,
            item_height: 22,
            items,
        };
        clamp_menu(&mut menu, self.width, self.height);
        self.menu = Some(menu);
    }

    fn open_record_menu(&mut self) {
        let Some(button) = self
            .buttons
            .iter()
            .find(|item| item.command == ID_RECORD_MENU)
        else {
            return;
        };
        let items = vec![
            MenuItem {
                label: "New\tCtrl+N".to_owned(),
                command: ID_NEW,
                checked: false,
                separator: false,
            },
            MenuItem {
                label: "Open\tCtrl+O".to_owned(),
                command: ID_OPEN,
                checked: false,
                separator: false,
            },
            MenuItem {
                label: String::new(),
                command: 0,
                checked: false,
                separator: true,
            },
            MenuItem {
                label: "10 FPS\tF1".to_owned(),
                command: ID_FPS_10,
                checked: self.fps == 10,
                separator: false,
            },
            MenuItem {
                label: "16 FPS\tF2".to_owned(),
                command: ID_FPS_16,
                checked: self.fps == 16,
                separator: false,
            },
            MenuItem {
                label: "33 FPS\tF3".to_owned(),
                command: ID_FPS_33,
                checked: self.fps == 33,
                separator: false,
            },
            MenuItem {
                label: String::new(),
                command: 0,
                checked: false,
                separator: true,
            },
            MenuItem {
                label: "Draw Selection\tCtrl+D".to_owned(),
                command: ID_DRAW_SELECTION,
                checked: false,
                separator: false,
            },
            MenuItem {
                label: "Capture Cursor\tCtrl+C".to_owned(),
                command: ID_CAPTURE_CURSOR,
                checked: self.capture_cursor,
                separator: false,
            },
            MenuItem {
                label: "Full Screen\tCtrl+F".to_owned(),
                command: ID_FULL_SCREEN,
                checked: self.full_screen,
                separator: false,
            },
        ];
        let mut menu = Menu {
            owner: MenuOwner::Main,
            x: button.area.x - 110,
            y: button.area.bottom() + 2,
            width: 220,
            item_height: 22,
            items,
        };
        clamp_menu(&mut menu, self.width, self.height);
        self.menu = Some(menu);
    }

    fn handle_menu_click(&mut self, owner: MenuOwner, x: i32, y: i32) -> bool {
        if owner == MenuOwner::Main
            && let Some(menu) = &self.menu
        {
            if menu.owner == owner && menu.area().contains(x, y) {
                let index = ((y - menu.y - 4) / menu.item_height) as usize;
                if let Some(item) = menu.items.get(index)
                    && !item.separator
                {
                    let command = item.command;
                    self.menu = None;
                    self.handle_command(command);
                    return true;
                }
            }
            self.menu = None;
            return true;
        }
        false
    }

    fn open_editor(&mut self) {
        if let Some(editor) = &self.editor {
            unsafe {
                XRaiseWindow(self.display, editor.window);
                XSetInputFocus(
                    self.display,
                    editor.window,
                    FOCUS_REVERT_TO_PARENT,
                    CURRENT_TIME,
                );
                XFlush(self.display);
            }
            return;
        }
        unsafe {
            let colors = self.colors;
            let editor_window = XCreateSimpleWindow(
                self.display,
                self.root,
                80,
                80,
                900,
                360,
                0,
                colors.border,
                colors.menu,
            );
            let title = CString::new(EDITOR_TITLE).unwrap();
            XStoreName(self.display, editor_window, title.as_ptr());
            let delete_name = CString::new("WM_DELETE_WINDOW").unwrap();
            let mut wm_delete = XInternAtom(self.display, delete_name.as_ptr(), 0);
            XSetWMProtocols(self.display, editor_window, &mut wm_delete, 1);
            XSelectInput(
                self.display,
                editor_window,
                KEY_PRESS_MASK
                    | BUTTON_PRESS_MASK
                    | BUTTON_RELEASE_MASK
                    | EXPOSURE_MASK
                    | STRUCTURE_NOTIFY_MASK,
            );
            XMapWindow(self.display, editor_window);
            XFlush(self.display);
            let mut editor = Editor {
                window: editor_window,
                width: 900,
                height: 360,
                scroll: 0,
                max_scroll: 0,
                context: None,
                dirty: true,
            };
            update_editor_scroll(&mut editor, self.frames.len());
            self.editor = Some(editor);
        }
    }

    fn open_gif(&mut self) {
        let Some(path) = open_gif_dialog() else {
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
                self.layout();
                self.open_editor();
                if let Some(editor) = &mut self.editor {
                    update_editor_scroll(editor, self.frames.len());
                    editor.dirty = true;
                }
                self.set_status(format!("Opened {path}."), false);
            }
            Err(error) => self.set_status(error, true),
        }
    }

    fn save_gif(&mut self) {
        if self.frames.is_empty() {
            self.set_status("There are no frames to save.", true);
            return;
        }
        let Some(path) = save_dialog() else {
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

    fn set_status(&mut self, text: impl Into<String>, error: bool) {
        self.status = text.into();
        self.status_error = error;
        self.dirty = true;
    }

    fn draw(&mut self) {
        unsafe {
            XClearWindow(self.display, self.window);
            let panel = Area {
                x: self.canvas.right(),
                y: 0,
                w: self.width - self.canvas.right(),
                h: self.height,
            };
            draw_fill(self.display, self.window, self.gc, panel, self.colors.panel);
            let grip = Area {
                x: 0,
                y: self.canvas.bottom(),
                w: self.canvas.right(),
                h: self.height - self.canvas.bottom(),
            };
            draw_fill(self.display, self.window, self.gc, grip, self.colors.dark);

            for button in &self.buttons {
                draw_button(self.display, self.window, self.gc, &self.colors, button);
            }
            let stats = format!(
                "Frames: {}\nDuration: {}",
                self.frames.len(),
                format_duration(self.total_duration_cs())
            );
            draw_text(
                self.display,
                self.window,
                self.gc,
                self.colors.text,
                &stats,
                self.canvas.right() + 8,
                152,
            );
            if !self.status.is_empty() {
                draw_text(
                    self.display,
                    self.window,
                    self.gc,
                    if self.status_error {
                        self.colors.accent
                    } else {
                        self.colors.weak
                    },
                    &self.status,
                    self.canvas.right() + 8,
                    192,
                );
            }
            if let Some(menu) = &self.menu
                && menu.owner == MenuOwner::Main
            {
                draw_menu(self.display, self.window, self.gc, &self.colors, menu);
            }
            XFlush(self.display);
        }

        if self.editor.as_ref().is_some_and(|editor| editor.dirty) {
            self.draw_editor();
        }
    }

    fn draw_editor(&mut self) {
        let Some(editor) = &mut self.editor else {
            return;
        };
        unsafe {
            XClearWindow(self.display, editor.window);
            let bg = Area {
                x: 0,
                y: 0,
                w: editor.width,
                h: editor.height,
            };
            draw_fill(self.display, editor.window, self.gc, bg, self.colors.menu);

            if self.frames.is_empty() {
                draw_text_center(
                    self.display,
                    editor.window,
                    self.gc,
                    self.colors.weak,
                    "No frames.",
                    bg,
                );
            }

            for index in 0..self.frames.len() {
                let card_x = 8 + index as i32 * CARD_WIDTH - editor.scroll;
                if card_x + CARD_WIDTH < 0 || card_x > editor.width {
                    continue;
                }
                let card = Area {
                    x: card_x,
                    y: 8,
                    w: CARD_WIDTH - 8,
                    h: CARD_HEIGHT,
                };
                draw_fill(
                    self.display,
                    editor.window,
                    self.gc,
                    card,
                    self.colors.panel,
                );
                draw_rgb_image(
                    self.display,
                    editor.window,
                    self.gc,
                    card.x + 4,
                    card.y + 4,
                    THUMB_WIDTH,
                    THUMB_HEIGHT,
                    &self.frames[index].image,
                );
                let border = if self.selected == Some(index) {
                    self.colors.highlight
                } else {
                    self.colors.border
                };
                draw_frame(self.display, editor.window, self.gc, card, border);
                let percent = if index == 0 {
                    100.0
                } else {
                    unchanged_percent(&self.frames[index].image, &self.frames[index - 1].image)
                };
                let badge = if index == 0 {
                    "Full".to_owned()
                } else {
                    format!("Green {percent:.0}%")
                };
                let badge_area = Area {
                    x: card.right() - 96,
                    y: card.y + 8,
                    w: 88,
                    h: 20,
                };
                draw_fill(
                    self.display,
                    editor.window,
                    self.gc,
                    badge_area,
                    self.colors.dark,
                );
                draw_text_center(
                    self.display,
                    editor.window,
                    self.gc,
                    self.colors.green,
                    &badge,
                    badge_area,
                );
                draw_text(
                    self.display,
                    editor.window,
                    self.gc,
                    self.colors.text,
                    &format!("Frame {}", index + 1),
                    card.x + 6,
                    card.bottom() - 10,
                );
            }

            let scrollbar = Area {
                x: 0,
                y: editor.height - 14,
                w: editor.width,
                h: 14,
            };
            draw_fill(
                self.display,
                editor.window,
                self.gc,
                scrollbar,
                self.colors.panel,
            );
            if editor.max_scroll > 0 {
                let thumb_width = (editor.width as i64 * editor.width as i64
                    / ((self.frames.len() as i32 * CARD_WIDTH + 16).max(editor.width) as i64))
                    as i32;
                let thumb_x = (editor.scroll as i64 * (editor.width - thumb_width) as i64
                    / editor.max_scroll as i64) as i32;
                let thumb = Area {
                    x: thumb_x,
                    y: scrollbar.y + 2,
                    w: thumb_width.max(24),
                    h: 10,
                };
                draw_fill(
                    self.display,
                    editor.window,
                    self.gc,
                    thumb,
                    self.colors.weak,
                );
            }

            if let Some(menu) = &editor.context {
                draw_menu(self.display, editor.window, self.gc, &self.colors, menu);
            }
            XFlush(self.display);
        }
        if let Some(editor) = &mut self.editor {
            editor.dirty = false;
        }
    }

    fn total_duration_cs(&self) -> u64 {
        self.frames.iter().map(|frame| frame.delay_cs as u64).sum()
    }
}

impl Editor {
    fn handle_menu_click(&mut self, x: i32, y: i32) -> Option<u32> {
        let Some(menu) = &self.context else {
            return None;
        };
        let mut command = None;
        if menu.area().contains(x, y) {
            let index = ((y - menu.y - 4) / menu.item_height) as usize;
            if let Some(item) = menu.items.get(index)
                && !item.separator
            {
                command = Some(item.command);
            }
        }
        self.context = None;
        self.dirty = true;
        command
    }
}
fn clamp_menu(menu: &mut Menu, width: i32, height: i32) {
    menu.x = menu.x.clamp(0, (width - menu.width).max(0));
    let menu_height = menu.height();
    if menu.y + menu_height > height {
        menu.y = (height - menu_height).max(0);
    }
}

fn editor_context_menu(x: i32, y: i32, width: i32, height: i32) -> Menu {
    let mut menu = Menu {
        owner: MenuOwner::Editor,
        x,
        y,
        width: 240,
        item_height: 22,
        items: vec![
            MenuItem {
                label: "Delete this frame".to_owned(),
                command: ID_DELETE_ONE,
                checked: false,
                separator: false,
            },
            MenuItem {
                label: "Delete even-numbered frames".to_owned(),
                command: ID_DELETE_EVEN,
                checked: false,
                separator: false,
            },
            MenuItem {
                label: "Delete from here to start".to_owned(),
                command: ID_DELETE_START,
                checked: false,
                separator: false,
            },
            MenuItem {
                label: "Delete from here to end".to_owned(),
                command: ID_DELETE_END,
                checked: false,
                separator: false,
            },
        ],
    };
    clamp_menu(&mut menu, width, height);
    menu
}

fn editor_index_at(editor: &Editor, x: i32) -> Option<usize> {
    let x = x + editor.scroll - 8;
    if x < 0 {
        return None;
    }
    Some((x / CARD_WIDTH) as usize)
}

fn update_editor_scroll(editor: &mut Editor, frame_count: usize) {
    let content = frame_count as i32 * CARD_WIDTH + 16;
    editor.max_scroll = (content - editor.width).max(0);
    editor.scroll = editor.scroll.clamp(0, editor.max_scroll);
}

fn as_any_window(event: &XEvent) -> Window {
    match event_kind(event) {
        BUTTON_PRESS => as_button(event).window,
        KEY_PRESS => as_key(event).window,
        EXPOSE => as_expose(event).window,
        CONFIGURE_NOTIFY => as_configure(event).window,
        CLIENT_MESSAGE => as_client(event).window,
        DESTROY_NOTIFY => as_destroy(event).window,
        _ => 0,
    }
}

fn draw_fill(display: Display, drawable: Drawable, gc: Gc, area: Area, pixel: u64) {
    if area.w <= 0 || area.h <= 0 {
        return;
    }
    unsafe {
        XSetForeground(display, gc, pixel);
        XFillRectangle(
            display,
            drawable,
            gc,
            area.x,
            area.y,
            area.w as u32,
            area.h as u32,
        );
    }
}

fn draw_frame(display: Display, drawable: Drawable, gc: Gc, area: Area, pixel: u64) {
    if area.w <= 0 || area.h <= 0 {
        return;
    }
    unsafe {
        XSetForeground(display, gc, pixel);
        XDrawRectangle(
            display,
            drawable,
            gc,
            area.x,
            area.y,
            area.w.saturating_sub(1) as u32,
            area.h.saturating_sub(1) as u32,
        );
    }
}

fn draw_text(display: Display, drawable: Drawable, gc: Gc, pixel: u64, text: &str, x: i32, y: i32) {
    if text.is_empty() {
        return;
    }
    unsafe {
        XSetForeground(display, gc, pixel);
        for (line, part) in text.lines().enumerate() {
            let bytes = part.as_bytes();
            XDrawString(
                display,
                drawable,
                gc,
                x,
                y + line as i32 * 18,
                bytes.as_ptr() as *const i8,
                bytes.len() as i32,
            );
        }
    }
}

fn draw_text_center(
    display: Display,
    drawable: Drawable,
    gc: Gc,
    pixel: u64,
    text: &str,
    area: Area,
) {
    let x = area.x + (area.w - text.len() as i32 * 6).max(0) / 2;
    let y = area.y + area.h / 2 + 5;
    draw_text(display, drawable, gc, pixel, text, x, y);
}

fn draw_button(display: Display, drawable: Drawable, gc: Gc, colors: &Colors, button: &Button) {
    draw_fill(display, drawable, gc, button.area, colors.button);
    draw_frame(display, drawable, gc, button.area, colors.border);
    draw_text_center(
        display,
        drawable,
        gc,
        if button.enabled {
            colors.text
        } else {
            colors.weak
        },
        &button.label,
        button.area,
    );
}

fn draw_menu(display: Display, drawable: Drawable, gc: Gc, colors: &Colors, menu: &Menu) {
    let area = menu.area();
    draw_fill(display, drawable, gc, area, colors.menu);
    draw_frame(display, drawable, gc, area, colors.border);
    for (index, item) in menu.items.iter().enumerate() {
        let item_area = Area {
            x: area.x + 2,
            y: area.y + 4 + index as i32 * menu.item_height,
            w: area.w - 4,
            h: menu.item_height,
        };
        if item.separator {
            draw_fill(
                display,
                drawable,
                gc,
                Area {
                    x: item_area.x + 6,
                    y: item_area.y + item_area.h / 2,
                    w: item_area.w - 12,
                    h: 1,
                },
                colors.border,
            );
        } else {
            if item.checked {
                draw_text(
                    display,
                    drawable,
                    gc,
                    colors.green,
                    "x",
                    item_area.x + 4,
                    item_area.y + 15,
                );
            }
            draw_text(
                display,
                drawable,
                gc,
                colors.text,
                &item.label,
                item_area.x + 20,
                item_area.y + 15,
            );
        }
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

fn default_gif_name() -> String {
    let stamp = Command::new("date")
        .arg("+%Y-%m-%d_%H%M")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|stamp| !stamp.is_empty())
        .unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_secs().to_string())
                .unwrap_or_else(|_| "0".to_owned())
        });
    format!("GIF_{stamp}.gif")
}

fn save_dialog() -> Option<String> {
    let filename = default_gif_name();
    if let Ok(output) = Command::new("zenity")
        .args([
            "--file-selection",
            "--save",
            "--confirm-overwrite",
            "--title=Save GIF",
            "--file-filter=GIF files | *.gif",
            &format!("--filename={filename}"),
        ])
        .output()
    {
        if output.status.success() {
            let path = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            if !path.is_empty() {
                return Some(path);
            }
        } else {
            return None;
        }
    }

    let home = std::env::var("HOME").ok()?;
    Some(format!("{home}/{filename}"))
}

fn open_gif_dialog() -> Option<String> {
    let output = Command::new("zenity")
        .args([
            "--file-selection",
            "--title=Open GIF",
            "--file-filter=GIF files | *.gif",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let path = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (!path.is_empty()).then_some(path)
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

#[derive(Clone, Copy)]
enum FrameAction {
    One(usize),
    Even,
    ToStart(usize),
    ToEnd(usize),
}
