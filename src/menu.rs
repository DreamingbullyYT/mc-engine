//! Lightweight client title/menu state and software-rasterized UI.
//! This is an original placeholder UI; official Minecraft textures/fonts are not included.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Title,
    Options,
    Multiplayer,
    Worlds,
    Realms,
    Video,
}

#[derive(Clone, Copy, Debug)]
struct Button {
    rect: [i32; 4],
    label: &'static str,
    action: Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Worlds,
    Multiplayer,
    Realms,
    Options,
    Quit,
    Music,
    Sound,
    Video,
    Done,
    CreateWorld,
    AddServer,
}

pub struct Menu {
    screen: Screen,
    cursor: [f64; 2],
    music: bool,
    sound: bool,
    message: String,
    focus: usize,
}

impl Default for Menu {
    fn default() -> Self {
        Self::new()
    }
}

impl Menu {
    pub fn new() -> Self {
        Self {
            screen: Screen::Title,
            cursor: [-1.0, -1.0],
            music: true,
            sound: true,
            message: String::new(),
            focus: 0,
        }
    }

    pub fn cursor_moved(&mut self, x: f64, y: f64) {
        self.cursor = [x, y];
    }

    pub fn move_focus(&mut self, delta: isize, width: u32, height: u32) {
        let count = self.buttons(width as i32, height as i32).len();
        if count > 0 {
            self.focus = (self.focus as isize + delta).rem_euclid(count as isize) as usize;
        }
    }

    pub fn activate_focus(&mut self, width: u32, height: u32) -> bool {
        let buttons = self.buttons(width as i32, height as i32);
        buttons
            .get(self.focus % buttons.len().max(1))
            .is_some_and(|button| self.activate(button.action))
    }

    pub fn back(&mut self) {
        self.screen = match self.screen {
            Screen::Title => Screen::Title,
            Screen::Options | Screen::Multiplayer | Screen::Worlds | Screen::Realms => {
                Screen::Title
            }
            Screen::Video => Screen::Options,
        };
        self.message.clear();
        self.focus = 0;
    }

    pub fn activate_hovered(&mut self, width: u32, height: u32) -> bool {
        let buttons = self.buttons(width as i32, height as i32);
        if let Some(button) = buttons.iter().find(|b| contains(b.rect, self.cursor)) {
            return self.activate(button.action);
        }
        false
    }

    pub fn click(&mut self, width: u32, height: u32, x: f64, y: f64) -> bool {
        self.cursor = [x, y];
        self.activate_hovered(width, height)
    }

    fn activate(&mut self, action: Action) -> bool {
        match action {
            Action::Worlds => {
                self.screen = Screen::Worlds;
                self.message.clear();
                self.focus = 0;
            }
            Action::Multiplayer => {
                self.screen = Screen::Multiplayer;
                self.message.clear();
                self.focus = 0;
            }
            Action::Realms => {
                self.screen = Screen::Realms;
                self.message.clear();
                self.focus = 0;
            }
            Action::Options => {
                self.screen = Screen::Options;
                self.message.clear();
                self.focus = 0;
            }
            Action::Quit => return true,
            Action::Music => {
                self.music = !self.music;
            }
            Action::Sound => {
                self.sound = !self.sound;
            }
            Action::Video => {
                self.screen = Screen::Video;
                self.focus = 0;
            }
            Action::Done => {
                self.back();
            }
            Action::CreateWorld => {
                self.message = "World generation is the next engine milestone.".into()
            }
            Action::AddServer => {
                self.message = "Server-list networking is not implemented yet.".into()
            }
        }
        false
    }

    fn buttons(&self, width: i32, height: i32) -> Vec<Button> {
        let scale = (width as f32 / 960.0).clamp(0.65, 2.0);
        let bw = (300.0 * scale) as i32;
        let bh = (34.0 * scale) as i32;
        let gap = (5.0 * scale) as i32;
        let x = (width - bw) / 2;
        let start = (height as f32 * 0.43) as i32;
        let make = |i: i32, label, action| Button {
            rect: [x, start + i * (bh + gap), bw, bh],
            label,
            action,
        };
        match self.screen {
            Screen::Title => vec![
                make(0, "SINGLEPLAYER", Action::Worlds),
                make(1, "MULTIPLAYER", Action::Multiplayer),
                make(2, "MINECRAFT REALMS", Action::Realms),
                make(3, "OPTIONS...", Action::Options),
                make(4, "QUIT GAME", Action::Quit),
            ],
            Screen::Options => vec![
                make(
                    0,
                    if self.music {
                        "MUSIC: ON"
                    } else {
                        "MUSIC: OFF"
                    },
                    Action::Music,
                ),
                make(
                    1,
                    if self.sound {
                        "SOUND: ON"
                    } else {
                        "SOUND: OFF"
                    },
                    Action::Sound,
                ),
                make(2, "VIDEO SETTINGS...", Action::Video),
                make(3, "DONE", Action::Done),
            ],
            Screen::Video => vec![
                make(0, "GRAPHICS: FAST", Action::Video),
                make(1, "RENDER DISTANCE: 8", Action::Video),
                make(2, "DONE", Action::Done),
            ],
            Screen::Worlds => vec![
                make(0, "CREATE NEW WORLD", Action::CreateWorld),
                make(1, "BACK", Action::Done),
            ],
            Screen::Multiplayer => vec![
                make(0, "ADD SERVER", Action::AddServer),
                make(1, "BACK", Action::Done),
            ],
            Screen::Realms => vec![make(0, "BACK", Action::Done)],
        }
    }

    pub fn draw(&self, width: u32, height: u32) -> Vec<u8> {
        self.draw_with_background(width, height, None)
    }

    /// Draw the menu over a decoded resource image, if supplied.
    pub fn draw_with_background(
        &self,
        width: u32,
        height: u32,
        background: Option<&crate::assets::ImageData>,
    ) -> Vec<u8> {
        let w = width.max(1) as usize;
        let h = height.max(1) as usize;
        let mut canvas = Canvas::new(w, h);
        if let Some(image) = background.filter(|image| image.is_valid()) {
            canvas.image_cover(image);
            canvas.darken(2, 3);
        } else {
            canvas.background();
        }
        let scale = (w as f32 / 960.0).clamp(0.65, 2.0);
        let title = match self.screen {
            Screen::Title => "MINECRAFT",
            Screen::Options => "OPTIONS",
            Screen::Video => "VIDEO SETTINGS",
            Screen::Worlds => "SELECT WORLD",
            Screen::Multiplayer => "MULTIPLAYER",
            Screen::Realms => "MINECRAFT REALMS",
        };
        let title_size = (4.0 * scale).max(2.0) as i32;
        canvas.text_center(
            title,
            (w as i32) / 2,
            h as i32 * 16 / 100,
            title_size,
            [255, 255, 255, 255],
            true,
        );
        if self.screen == Screen::Title {
            canvas.text_center(
                "JAVA EDITION",
                (w as i32) / 2,
                h as i32 * 25 / 100,
                (scale.max(1.0)) as i32,
                [255, 240, 100, 255],
                true,
            );
        }
        let buttons = self.buttons(w as i32, h as i32);
        for (index, button) in buttons.into_iter().enumerate() {
            let hovered = contains(button.rect, self.cursor) || index == self.focus;
            canvas.button(button.rect, hovered);
            canvas.text_center(
                button.label,
                button.rect[0] + button.rect[2] / 2,
                button.rect[1] + button.rect[3] / 2,
                (scale.max(1.0)) as i32,
                if hovered {
                    [255, 255, 255, 255]
                } else {
                    [220, 220, 220, 255]
                },
                true,
            );
        }
        if self.screen == Screen::Worlds {
            canvas.text_center(
                "NO WORLDS FOUND",
                w as i32 / 2,
                h as i32 * 34 / 100,
                (scale.max(1.0)) as i32,
                [235, 235, 235, 255],
                true,
            );
        } else if self.screen == Screen::Multiplayer {
            canvas.text_center(
                "NO SERVERS SAVED",
                w as i32 / 2,
                h as i32 * 34 / 100,
                (scale.max(1.0)) as i32,
                [235, 235, 235, 255],
                true,
            );
        } else if self.screen == Screen::Realms {
            canvas.text_center(
                "REALMS CONNECTION NOT IMPLEMENTED",
                w as i32 / 2,
                h as i32 * 34 / 100,
                (scale.max(1.0)) as i32,
                [235, 235, 235, 255],
                true,
            );
        }
        if !self.message.is_empty() {
            canvas.text_center(
                &self.message,
                w as i32 / 2,
                h as i32 * 82 / 100,
                scale.max(1.0) as i32,
                [255, 230, 120, 255],
                true,
            );
        }
        canvas.text_center(
            "MC-ENGINE  |  VANILLA CLIENT PROTOTYPE",
            w as i32 / 2,
            h as i32 - (12.0 * scale) as i32,
            scale.max(1.0) as i32,
            [180, 190, 200, 255],
            false,
        );
        canvas.pixels
    }
}

fn contains(rect: [i32; 4], point: [f64; 2]) -> bool {
    point[0] >= rect[0] as f64
        && point[0] < (rect[0] + rect[2]) as f64
        && point[1] >= rect[1] as f64
        && point[1] < (rect[1] + rect[3]) as f64
}

struct Canvas {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Canvas {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![0; width * height * 4],
        }
    }

    fn pixel(&mut self, x: i32, y: i32, color: [u8; 4]) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let i = (y as usize * self.width + x as usize) * 4;
        self.pixels[i..i + 4].copy_from_slice(&color);
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: [u8; 4]) {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = (x + w).min(self.width as i32);
        let y1 = (y + h).min(self.height as i32);
        for py in y0..y1 {
            for px in x0..x1 {
                self.pixel(px, py, color);
            }
        }
    }

    fn image_cover(&mut self, image: &crate::assets::ImageData) {
        let source_w = image.width as usize;
        let source_h = image.height as usize;
        let scale = (self.width as f64 / source_w as f64).max(self.height as f64 / source_h as f64);
        let drawn_w = (source_w as f64 * scale).round() as usize;
        let drawn_h = (source_h as f64 * scale).round() as usize;
        let crop_x = drawn_w.saturating_sub(self.width) / 2;
        let crop_y = drawn_h.saturating_sub(self.height) / 2;
        for y in 0..self.height {
            let sy = ((y + crop_y) as f64 / scale).floor() as usize;
            for x in 0..self.width {
                let sx = ((x + crop_x) as f64 / scale).floor() as usize;
                let src = (sy.min(source_h - 1) * source_w + sx.min(source_w - 1)) * 4;
                let dst = (y * self.width + x) * 4;
                self.pixels[dst..dst + 4].copy_from_slice(&image.rgba[src..src + 4]);
            }
        }
    }

    fn darken(&mut self, numerator: u16, denominator: u16) {
        for pixel in self.pixels.as_chunks_mut::<4>().0 {
            for channel in &mut pixel[..3] {
                *channel = (*channel as u16 * numerator / denominator) as u8;
            }
        }
    }

    fn background(&mut self) {
        for y in 0..self.height as i32 {
            let t = y as f32 / self.height.max(1) as f32;
            let c = [
                (20.0 + 45.0 * t) as u8,
                (54.0 + 82.0 * t) as u8,
                (100.0 + 105.0 * t) as u8,
                255,
            ];
            self.rect(0, y, self.width as i32, 1, c);
        }
        // Stylized, original distant landscape silhouette.
        let mid = self.height as i32 * 58 / 100;
        for x in 0..self.width as i32 {
            let n = (x * 37 + x / 5 * 13) % 97;
            let ridge = mid - n * self.height as i32 / 520;
            self.rect(x, ridge, 1, self.height as i32 - ridge, [44, 66, 82, 255]);
            let lower = mid
                + self.height as i32 * 8 / 100
                + ((x * 19 + x / 3) % 65) * self.height as i32 / 520;
            self.rect(x, lower, 1, self.height as i32 - lower, [29, 48, 58, 255]);
        }
        // Soft dark overlay for readable UI.
        for y in 0..self.height as i32 {
            for x in 0..self.width as i32 {
                let i = (y as usize * self.width + x as usize) * 4;
                self.pixels[i] = (self.pixels[i] as u16 * 3 / 5) as u8;
                self.pixels[i + 1] = (self.pixels[i + 1] as u16 * 3 / 5) as u8;
                self.pixels[i + 2] = (self.pixels[i + 2] as u16 * 3 / 5) as u8;
            }
        }
    }

    fn button(&mut self, rect: [i32; 4], hover: bool) {
        let [x, y, w, h] = rect;
        self.rect(x, y + 2, w, h, [0, 0, 0, 255]);
        self.rect(x, y, w, h, [80, 80, 80, 255]);
        self.rect(
            x + 1,
            y + 1,
            w - 2,
            h - 2,
            if hover {
                [125, 125, 125, 255]
            } else {
                [52, 52, 52, 255]
            },
        );
        self.rect(
            x + 2,
            y + 2,
            w - 4,
            h - 4,
            if hover {
                [170, 170, 170, 255]
            } else {
                [105, 105, 105, 255]
            },
        );
        self.rect(x + 2, y + h - 3, w - 4, 1, [35, 35, 35, 255]);
    }

    fn text_center(
        &mut self,
        text: &str,
        center_x: i32,
        center_y: i32,
        scale: i32,
        color: [u8; 4],
        shadow: bool,
    ) {
        let scale = scale.max(1);
        let chars: Vec<char> = text.chars().collect();
        let total = chars.len() as i32 * 6 * scale - scale;
        let start_x = center_x - total / 2;
        let start_y = center_y - 7 * scale / 2;
        for (index, ch) in chars.iter().enumerate() {
            let glyph = glyph(*ch);
            for (row, bits) in glyph.iter().enumerate() {
                for (col, bit) in bits.chars().enumerate() {
                    if bit == '1' {
                        let x = start_x + index as i32 * 6 * scale + col as i32 * scale;
                        let y = start_y + row as i32 * scale;
                        if shadow {
                            self.rect(x + scale, y + scale, scale, scale, [0, 0, 0, 255]);
                        }
                        self.rect(x, y, scale, scale, color);
                    }
                }
            }
        }
    }
}

fn glyph(ch: char) -> [&'static str; 7] {
    match ch.to_ascii_uppercase() {
        'A' => [
            "01110", "10001", "10001", "11111", "10001", "10001", "10001",
        ],
        'B' => [
            "11110", "10001", "10001", "11110", "10001", "10001", "11110",
        ],
        'C' => [
            "01111", "10000", "10000", "10000", "10000", "10000", "01111",
        ],
        'D' => [
            "11110", "10001", "10001", "10001", "10001", "10001", "11110",
        ],
        'E' => [
            "11111", "10000", "10000", "11110", "10000", "10000", "11111",
        ],
        'F' => [
            "11111", "10000", "10000", "11110", "10000", "10000", "10000",
        ],
        'G' => [
            "01111", "10000", "10000", "10111", "10001", "10001", "01111",
        ],
        'H' => [
            "10001", "10001", "10001", "11111", "10001", "10001", "10001",
        ],
        'I' => [
            "11111", "00100", "00100", "00100", "00100", "00100", "11111",
        ],
        'J' => [
            "00111", "00010", "00010", "00010", "10010", "10010", "01100",
        ],
        'K' => [
            "10001", "10010", "10100", "11000", "10100", "10010", "10001",
        ],
        'L' => [
            "10000", "10000", "10000", "10000", "10000", "10000", "11111",
        ],
        'M' => [
            "10001", "11011", "10101", "10101", "10001", "10001", "10001",
        ],
        'N' => [
            "10001", "11001", "10101", "10011", "10001", "10001", "10001",
        ],
        'O' => [
            "01110", "10001", "10001", "10001", "10001", "10001", "01110",
        ],
        'P' => [
            "11110", "10001", "10001", "11110", "10000", "10000", "10000",
        ],
        'Q' => [
            "01110", "10001", "10001", "10001", "10101", "10010", "01101",
        ],
        'R' => [
            "11110", "10001", "10001", "11110", "10100", "10010", "10001",
        ],
        'S' => [
            "01111", "10000", "10000", "01110", "00001", "00001", "11110",
        ],
        'T' => [
            "11111", "00100", "00100", "00100", "00100", "00100", "00100",
        ],
        'U' => [
            "10001", "10001", "10001", "10001", "10001", "10001", "01110",
        ],
        'V' => [
            "10001", "10001", "10001", "10001", "10001", "01010", "00100",
        ],
        'W' => [
            "10001", "10001", "10001", "10101", "10101", "10101", "01010",
        ],
        'X' => [
            "10001", "10001", "01010", "00100", "01010", "10001", "10001",
        ],
        'Y' => [
            "10001", "10001", "01010", "00100", "00100", "00100", "00100",
        ],
        'Z' => [
            "11111", "00001", "00010", "00100", "01000", "10000", "11111",
        ],
        '0' => [
            "01110", "10001", "10011", "10101", "11001", "10001", "01110",
        ],
        '1' => [
            "00100", "01100", "00100", "00100", "00100", "00100", "01110",
        ],
        '2' => [
            "01110", "10001", "00001", "00010", "00100", "01000", "11111",
        ],
        '3' => [
            "11110", "00001", "00001", "01110", "00001", "00001", "11110",
        ],
        '4' => [
            "00010", "00110", "01010", "10010", "11111", "00010", "00010",
        ],
        '5' => [
            "11111", "10000", "10000", "11110", "00001", "00001", "11110",
        ],
        '6' => [
            "01110", "10000", "10000", "11110", "10001", "10001", "01110",
        ],
        '7' => [
            "11111", "00001", "00010", "00100", "01000", "01000", "01000",
        ],
        '8' => [
            "01110", "10001", "10001", "01110", "10001", "10001", "01110",
        ],
        '9' => [
            "01110", "10001", "10001", "01111", "00001", "00001", "01110",
        ],
        ':' => [
            "00000", "00100", "00100", "00000", "00100", "00100", "00000",
        ],
        '.' => [
            "00000", "00000", "00000", "00000", "00000", "00110", "00110",
        ],
        '-' => [
            "00000", "00000", "00000", "11111", "00000", "00000", "00000",
        ],
        '|' => [
            "00100", "00100", "00100", "00100", "00100", "00100", "00100",
        ],
        '!' => [
            "00100", "00100", "00100", "00100", "00100", "00000", "00100",
        ],
        ' ' => [
            "00000", "00000", "00000", "00000", "00000", "00000", "00000",
        ],
        _ => [
            "00000", "00000", "00000", "00000", "00000", "00000", "00000",
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_focus_wraps_and_enter_activates_title_buttons() {
        let mut menu = Menu::new();
        menu.move_focus(-1, 960, 540);
        assert_eq!(menu.focus, 4);
        menu.move_focus(1, 960, 540);
        assert_eq!(menu.focus, 0);
        assert!(!menu.activate_focus(960, 540));
        assert_eq!(menu.screen, Screen::Worlds);
    }

    #[test]
    fn title_menu_has_expected_navigation_buttons() {
        let menu = Menu::new();
        let buttons = menu.buttons(960, 540);
        assert_eq!(buttons.len(), 5);
        assert_eq!(buttons[0].label, "SINGLEPLAYER");
        assert_eq!(buttons[4].action, Action::Quit);
    }

    #[test]
    fn options_toggle_and_done_return_to_title() {
        let mut menu = Menu::new();
        let (x, y) = (480.0, 359.0);
        menu.click(960, 540, x, y);
        assert_eq!(menu.screen, Screen::Options);
        let button = menu.buttons(960, 540)[0];
        menu.click(
            960,
            540,
            (button.rect[0] + 10) as f64,
            (button.rect[1] + 10) as f64,
        );
        assert!(!menu.music);
        let done = *menu.buttons(960, 540).last().unwrap();
        menu.click(
            960,
            540,
            (done.rect[0] + 10) as f64,
            (done.rect[1] + 10) as f64,
        );
        assert_eq!(menu.screen, Screen::Title);
    }

    #[test]
    fn escape_back_from_video_settings_returns_to_options() {
        let mut menu = Menu::new();
        menu.screen = Screen::Options;
        menu.screen = Screen::Video;
        menu.back();
        assert_eq!(menu.screen, Screen::Options);
    }

    #[test]
    fn quit_action_returns_exit_signal() {
        let mut menu = Menu::new();
        let quit = *menu.buttons(960, 540).last().unwrap();
        assert!(menu.click(
            960,
            540,
            (quit.rect[0] + 10) as f64,
            (quit.rect[1] + 10) as f64
        ));
    }

    #[test]
    fn decoded_background_is_scaled_and_darkened_without_changing_canvas_size() {
        let menu = Menu::new();
        let image = crate::assets::ImageData {
            width: 1,
            height: 1,
            rgba: vec![200, 100, 50, 255],
        };
        let pixels = menu.draw_with_background(960, 540, Some(&image));
        assert_eq!(pixels.len(), 960 * 540 * 4);
        assert_eq!(&pixels[0..4], &[133, 66, 33, 255]);
    }

    #[test]
    fn invalid_image_falls_back_to_generated_background() {
        let menu = Menu::new();
        let invalid = crate::assets::ImageData {
            width: 0,
            height: 0,
            rgba: vec![],
        };
        assert_eq!(
            menu.draw(16, 9),
            menu.draw_with_background(16, 9, Some(&invalid))
        );
    }

    #[test]
    fn rasterizer_outputs_rgba_for_requested_dimensions() {
        let menu = Menu::new();
        let image = menu.draw(128, 72);
        assert_eq!(image.len(), 128 * 72 * 4);
        assert!(image.iter().any(|byte| *byte != 0));
    }
}
