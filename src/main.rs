use minifb::{Key, Scale, Window, WindowOptions};
use rand::RngExt;
use std::env::args;
use std::ops::Add;
use std::thread;
use std::time::{Duration, Instant};
const FONT: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];
struct Chip {
    memory: [u8; 4096],
    registry: [u8; 16],
    index: u16,
    pc: u16,
    stack: Vec<u16>,
    delay_timer: u8,
    sound_timer: u8,
    display: [bool; 2048],
    keypad: [bool; 16],
    waiting_key: Option<u8>,
}

impl Chip {
    fn new() -> Self {
        let mut chip = Self {
            memory: [0; 4096],
            registry: [0u8; 16],
            index: 0,
            pc: 0x200,
            stack: Vec::with_capacity(16),
            delay_timer: 0,
            sound_timer: 0,
            display: [false; 2048],
            keypad: [false; 16],
            waiting_key: None,
        };
        chip.memory[0x050..0x050 + FONT.len()].copy_from_slice(&FONT);
        chip
    }

    fn load_rom(&mut self, rom: &[u8]) {
        self.memory[0x200..0x200 + rom.len()].copy_from_slice(rom);
    }

    fn fetch(&mut self) -> u16 {
        let addr = self.pc as usize;
        let hi = self.memory[addr] as u16;
        let lo = self.memory[addr + 1] as u16;
        self.pc += 2;
        (hi << 8) | lo
    }

    fn execute(&mut self, op: u16) {
        let x = ((op & 0x0F00) >> 8) as usize;
        let y = ((op & 0x00F0) >> 4) as usize;
        let n = (op & 0x000F) as usize;
        let nn = (op & 0x00FF) as u8;
        let nnn = op & 0x0FFF;
        match op & 0xF000 {
            // 00E0 (clear screen)
            0x0000 if op == 0x00E0 => self.display = [false; 2048],

            0x0000 if op == 0x00EE => self.pc = self.stack.pop().expect("Error the stack is empty"),

            // 1NNN (jump)
            0x1000 => self.pc = nnn,

            // 2NNN (calls the subroutine)
            0x2000 => {
                self.stack.push(self.pc);
                self.pc = nnn;
            }

            // 3XNN (skip one instruction if the value in VX is equal to NN)
            0x3000 => {
                if self.registry[x].eq(&nn) {
                    self.pc += 2
                }
            }

            // 4XNN (skip one instruction if the value in VX is not equal to NN)
            0x4000 => {
                if !self.registry[x].eq(&nn) {
                    self.pc += 2
                }
            }

            // 5XY0 (skips if the values in VX and VY are equal)
            0x5000 => {
                if self.registry[x].eq(&self.registry[y]) {
                    self.pc += 2
                }
            }

            // 9XY0 (skips if the values in VX and VY are not equal)
            0x9000 => {
                if !self.registry[x].eq(&self.registry[y]) {
                    self.pc += 2
                }
            }

            // 6XNN (set register VX)
            0x6000 => self.registry[x] = nn,

            // 7XNN (add value to register VX)
            0x7000 => self.registry[x] = self.registry[x].wrapping_add(nn),

            // 8XYN (arithmitic operations)
            0x8000 => {
                match op & 0x000F {
                    // 8XY0 Set
                    0x0000 => self.registry[x] = self.registry[y],
                    // 8XY1 Binary OR
                    0x0001 => self.registry[x] |= self.registry[y],

                    // 8XY2 Binary AND
                    0x0002 => self.registry[x] &= self.registry[y],

                    // 8XY3 Binary XOR
                    0x0003 => self.registry[x] ^= self.registry[y],

                    // 8XY4 Binary ADD
                    0x0004 => {
                        let (sum, overflow) = self.registry[x].overflowing_add(self.registry[y]);
                        self.registry[x] = sum;

                        if overflow.eq(&true) {
                            self.registry[0xf] = 1;
                        } else {
                            self.registry[0xf] = 0;
                        }
                    }

                    // 8XY5 Subtract
                    0x0005 => {
                        let original_x = self.registry[x];
                        let original_y = self.registry[y];

                        self.registry[x] = self.registry[x].wrapping_sub(self.registry[y]);

                        if original_x >= original_y {
                            self.registry[0xf] = 1;
                        } else {
                            self.registry[0xf] = 0;
                        }
                    }

                    // 8XY7 Subtract
                    0x0007 => {
                        let original_x = self.registry[x];
                        let original_y = self.registry[y];

                        self.registry[x] = self.registry[y].wrapping_sub(self.registry[x]);

                        if original_y >= original_x {
                            self.registry[0xf] = 1;
                        } else {
                            self.registry[0xf] = 0;
                        }
                    }

                    // 8XY6 right Shift
                    0x0006 => {
                        let value = self.registry[y];
                        self.registry[x] = self.registry[y];
                        self.registry[x] >>= 1;

                        self.registry[0xF] = value & 1;
                    }

                    // 8XYE left Shift
                    0x000E => {
                        let value = self.registry[y];
                        self.registry[x] = self.registry[y];
                        self.registry[x] <<= 1;

                        self.registry[0xF] = (value & 0x80) >> 7;
                    }
                    _ => println!("unknown arithmitic opcode {:04X}", op),
                }
            }

            // ANNN (set index register I)
            0xA000 => self.index = nnn,

            // BNNN (Jump with offset)
            0xB000 => self.pc = nnn.add(self.registry[0] as u16),

            // CXNN (Random)
            0xC000 => {
                let mut rng = rand::rng();
                let random_u8: u8 = rng.random();
                self.registry[x] = random_u8 & nn;
            }

            // DXYN (display/draw)
            0xD000 => self.draw(x, y, n),

            // EXNN (Skip if key)
            0xE000 => match op & 0x00FF {
                0x009E => {
                    let key = (self.registry[x] & 0xF) as usize;
                    if self.keypad[key] {
                        self.pc += 2;
                    }
                }
                0x00A1 => {
                    let key = (self.registry[x] & 0xF) as usize;
                    if !self.keypad[key] {
                        self.pc += 2;
                    }
                }
                _ => println!("unknown skip if key opcode {:04X}", op),
            },

            // FXNN
            0xF000 => {
                match op & 0x00FF {
                    // Timers
                    0x0007 => self.registry[x] = self.delay_timer,
                    0x0015 => self.delay_timer = self.registry[x],
                    0x0018 => self.sound_timer = self.registry[x],

                    // Add to index
                    0x001E => {
                        let (sum, overflow) = self.index.overflowing_add(self.registry[x] as u16);
                        self.index = sum;
                        if overflow {
                            self.registry[0xF] = 1
                        };
                    }

                    // Get key
                    0x000A => match self.waiting_key {
                        Some(k) if !self.keypad[k as usize] => {
                            self.registry[x] = k;
                            self.waiting_key = None;
                        }
                        Some(_) => self.pc -= 2,
                        None => {
                            self.waiting_key =
                                self.keypad.iter().position(|&down| down).map(|i| i as u8);
                            self.pc -= 2;
                        }
                    },
                    // Font chatacter
                    0x0029 => self.index = 0x050 + (self.registry[x] as u16 & 0x000F) * 5,
                    // Binary-coded decimal conversion
                    0x0033 => {
                        let value = self.registry[x];
                        self.memory[self.index as usize] = value / 100;
                        self.memory[self.index as usize + 1] = (value / 10) % 10;
                        self.memory[self.index as usize + 2] = value % 10;
                    }
                    // Store memory
                    0x0055 => {
                        for i in 0..=x {
                            self.memory[self.index as usize + i] = self.registry[i];
                        }
                    }
                    // Load memory
                    0x0065 => {
                        for i in 0..=x {
                            self.registry[i] = self.memory[self.index as usize + i];
                        }
                    }
                    _ => println!("unknown FXNN opcode {:04X}", op),
                }
            }

            // Default statement
            _ => println!("unknown opcode {:04X}", op),
        }
    }

    fn draw(&mut self, mut x: usize, mut y: usize, n: usize) {
        x = (self.registry[x] & 63) as usize;
        y = (self.registry[y] & 31) as usize;
        self.registry[0xF] = 0x0;

        for row in 0..n {
            let sprite = self.memory[self.index as usize + row];
            let screen_y = y + row;
            if screen_y >= 32 {
                break;
            };

            for col in 0..8 {
                let sprite_bit = (sprite >> (7 - col)) & 1;
                let screen_x = x + col;
                if screen_x >= 64 {
                    break;
                };
                let display_index = screen_y * 64 + screen_x;

                if sprite_bit == 1 {
                    if self.display[display_index] {
                        self.registry[0xF] = 1;
                    }
                    self.display[display_index] = !self.display[display_index];
                }
            }
        }
    }
}
fn main() {
    let rom_path = args().nth(1).unwrap_or_else(|| {
        eprintln!("Usage: chip8 <rom_path> [instructions_per_second]");
        std::process::exit(1);
    });

    const FRAME_PER_SECOND: i32 = 60;
    let instr_per_second = match args().nth(2) {
        Some(num_str) => num_str.parse::<i32>().unwrap_or_else(|_| {
            eprintln!("Error: '{}' is not a valid number.", num_str);
            std::process::exit(1);
        }),
        None => 700,
    };
    let instr_per_frame: i32 = instr_per_second / FRAME_PER_SECOND;

    let key_map = [
        minifb::Key::X,
        minifb::Key::Key1,
        minifb::Key::Key2,
        minifb::Key::Key3,
        minifb::Key::Q,
        minifb::Key::W,
        minifb::Key::E,
        minifb::Key::A,
        minifb::Key::S,
        minifb::Key::D,
        minifb::Key::Z,
        minifb::Key::C,
        minifb::Key::Key4,
        minifb::Key::R,
        minifb::Key::F,
        minifb::Key::V,
    ];
    let mut window = Window::new(
        "CHIP-8",
        64,
        32,
        WindowOptions {
            scale: Scale::X16,
            ..WindowOptions::default()
        },
    )
    .expect("could not open window");
    let mut buffer = vec![0u32; 2048];

    let mut chip: Chip = Chip::new();
    let rom = std::fs::read(rom_path).expect("could not read ROM");
    chip.load_rom(&rom);

    let mut next = Instant::now();
    let frame = Duration::from_micros(16_667);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        chip.delay_timer = chip.delay_timer.saturating_sub(1);
        chip.sound_timer = chip.sound_timer.saturating_sub(1);

        for i in 0..chip.keypad.len() {
            chip.keypad[i] = window.is_key_down(key_map[i])
        }

        for _i in 0..instr_per_frame {
            let op = chip.fetch();
            chip.execute(op);
        }

        for i in 0..2048 {
            let is_on = chip.display[i];
            let colour = if is_on { 0xFFFFFF } else { 0x000000 };
            buffer[i] = colour;
        }

        window.update_with_buffer(&buffer, 64, 32).unwrap();

        next += frame;
        let now = Instant::now();
        if next > now {
            thread::sleep(next - now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fetch_and_basic_opcodes() {
        let mut chip = Chip::new();
        // 61AB: V1 = 0xAB, 7105: V1 += 5 (0xB0), 1200: jump to 0x200
        chip.load_rom(&[0x61, 0xAB, 0x71, 0x05, 0x12, 0x00]);

        let op1 = chip.fetch();
        assert_eq!(op1, 0x61AB);
        chip.execute(op1);
        assert_eq!(chip.registry[1], 0xAB);

        let op2 = chip.fetch();
        chip.execute(op2);
        assert_eq!(chip.registry[1], 0xB0);

        let op3 = chip.fetch();
        chip.execute(op3);
        assert_eq!(chip.pc, 0x200);
    }

    #[test]
    fn test_bcd_conversion() {
        let mut chip = Chip::new();
        chip.index = 0x300;
        chip.registry[2] = 239;
        chip.execute(0xF233);

        assert_eq!(chip.memory[0x300], 2);
        assert_eq!(chip.memory[0x301], 3);
        assert_eq!(chip.memory[0x302], 9);
    }

    #[test]
    fn test_subroutine_call_and_return() {
        let mut chip = Chip::new();
        chip.load_rom(&[0x22, 0x04, 0x00, 0x00, 0x00, 0xEE]);

        let call_op = chip.fetch();
        chip.execute(call_op);
        assert_eq!(chip.pc, 0x204);
        assert_eq!(chip.stack, vec![0x202]);

        let ret_op = chip.fetch();
        chip.execute(ret_op);
        assert_eq!(chip.pc, 0x202);
        assert!(chip.stack.is_empty());
    }

    #[test]
    fn test_draw_and_collision() {
        let mut chip = Chip::new();
        chip.index = 0x300;
        chip.memory[0x300] = 0b1000_0000;
        chip.registry[0] = 10;
        chip.registry[1] = 5;

        chip.execute(0xD011);
        assert!(chip.display[5 * 64 + 10]);
        assert_eq!(chip.registry[0xF], 0);

        // Drawing the same pixel again toggles it off and sets VF = 1.
        chip.execute(0xD011);
        assert!(!chip.display[5 * 64 + 10]);
        assert_eq!(chip.registry[0xF], 1);
    }
}
