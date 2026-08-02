use core::fmt::{self};
use lazy_static::lazy_static;
use spin::Mutex;

const BUFFER_HEIGHT: usize = 25;
const BUFFER_WIDTH: usize = 80;
const FONT_COLOR: Color = Color::Yellow;
const ERR_FONT_COLOR: Color = Color::Red;
const BACKGROUND_COLOR: Color = Color::Black;

lazy_static! {
    pub static ref WRITER: Mutex<Writer> = Mutex::new(Writer {
        cursor_position: 0,
        color_code: ColorCode::new(FONT_COLOR, BACKGROUND_COLOR),
        buffer: unsafe { &mut *(0xb8000 as *mut Buffer) },
    });
}

#[allow(dead_code)]
#[derive(Clone, Debug, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Color {
    Black = 0x0,
    Blue = 0x1,
    Green = 0x2,
    Cyan = 0x3,
    Red = 0x4,
    Magenta = 0x5,
    Brown = 0x6,
    LightGray = 0x7,
    DarkGray = 0x8,
    LightBlue = 0x9,
    LightGreen = 0xA,
    LightCyan = 0xB,
    LightRed = 0xC,
    Pink = 0xD,
    Yellow = 0xE,
    White = 0xF,
}

#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct ColorCode(u8);

impl ColorCode {
    fn new(foreground: Color, background: Color) -> ColorCode {
        ColorCode((background as u8) << 4 | (foreground as u8))
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Character {
    ascii_character: u8,
    color_code: ColorCode,
}

#[repr(transparent)]
struct Buffer {
    chars: [[Character; BUFFER_WIDTH]; BUFFER_HEIGHT],
}

pub struct Writer {
    cursor_position: usize,
    color_code: ColorCode,
    buffer: &'static mut Buffer,
}

impl Writer {
    fn write_byte(&mut self, byte: u8) -> () {
        match byte {
            b'\n' => self.new_line(),
            byte => {
                if self.cursor_position >= BUFFER_WIDTH {
                    self.new_line();
                }

                let row: usize = BUFFER_HEIGHT - 1;
                let column: usize = self.cursor_position;

                let color_code = self.color_code;
                self.buffer.chars[row][column] = Character {
                    ascii_character: byte,
                    color_code,
                };

                self.cursor_position += 1;
            }
        }
    }

    fn write_line(&mut self, string: &str) {
        for byte in string.bytes() {
            match byte {
                0x20..=0x7F | b'\n' => self.write_byte(byte),
                _ => self.write_byte(0xfe),
            }
        }
    }

    fn new_line(&mut self) {
        for row in 1..BUFFER_HEIGHT {
            for column in 0..BUFFER_WIDTH {
                let character = self.buffer.chars[row][column];
                self.buffer.chars[row - 1][column] = character;
            }
        }

        self.clear_row(BUFFER_HEIGHT - 1);
        self.cursor_position = 0;
    }

    fn clear_row(&mut self, row: usize) {
        let blank_char = Character {
            ascii_character: b' ',
            color_code: self.color_code,
        };

        for c in 0..BUFFER_WIDTH {
            self.buffer.chars[row][c] = blank_char;
        }
    }

    fn set_color(&mut self, color: ColorCode) {
        self.color_code = color;
    }
}

impl fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_line(s);
        Ok(())
    }
}

//------------------------------------------------------

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;

    let mut wrt = WRITER.lock();

    wrt.set_color(ColorCode::new(FONT_COLOR, BACKGROUND_COLOR));
    wrt.write_fmt(args).unwrap();
}

#[doc(hidden)]
pub fn _eprint(args: fmt::Arguments) {
    use core::fmt::Write;

    let mut wrt = WRITER.lock();

    wrt.set_color(ColorCode::new(ERR_FONT_COLOR, BACKGROUND_COLOR));
    wrt.write_fmt(args).unwrap();
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::vga::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::print!("\n")
    };
    ($($arg:tt)*) => {
        $crate::print!($($arg)*);
        $crate::print!("\n");
    };
}

#[macro_export]
macro_rules! eprint {
    ($($arg:tt)*) => ($crate::vga::_eprint(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! eprintln {
    () => {
        $crate::eprint!("\n");
    };
    ($($arg:tt)*) => {
        $crate::eprint!($($arg)*);
        $crate::eprint!("\n");
    };
}

//------------------------------------------------------
#[test_case]
fn test_println_s() {
    println!("test_println_s out");
}

#[test_case]
fn test_println_p() {
    for _ in 0..100 {
        println!("test_println_p out");
    }
}

#[test_case]
fn test_println_eq() {
    let test_string: &str = "Lorem ipsum dolor sit amet, consectetur adipiscing elit.";
    println!("{}", test_string);

    for (ind, ch) in test_string.chars().enumerate() {
        let screen_char = WRITER.lock().buffer.chars[BUFFER_HEIGHT - 2][ind];
        assert_eq!(char::from(screen_char.ascii_character), ch);
    }
}
