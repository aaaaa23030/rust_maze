mod doors;
mod render;
mod walls;
mod world;
mod keys;

use std::io::{self, Write};
use world::{DoorResult, MoveResult, Movement, World};

// Подключаем стандартную функцию Windows для чтения одиночного нажатия клавиши без Enter
#[cfg(windows)]
extern "C" {
    fn _getch() -> i32;
}

enum KeyAction {
    Forward,
    Backward,
    Left,
    Right,
    TurnLeft,
    TurnRight,
    OpenDoor,
    Quit,
    Unknown,
}

#[cfg(windows)]
fn read_key() -> KeyAction {
    unsafe {
        let ch = _getch();
        // Специальные клавиши (стрелки, F1-F12 и т.д.) в Windows возвращают префикс 0 или 224 (0xE0)
        if ch == 0 || ch == 224 {
            let ext = _getch();
            return match ext {
                72 => KeyAction::Forward,   // Стрелка Вверх
                80 => KeyAction::Backward,  // Стрелка Вниз
                75 => KeyAction::TurnLeft,  // Стрелка Влево
                77 => KeyAction::TurnRight, // Стрелка Вправо
                _ => KeyAction::Unknown,
            };
        }

        match ch as u8 {
            b'w' | b'W' | 0xE6 | 0x96 => KeyAction::Forward,   // W или Ц (CP866)
            b's' | b'S' | 0xEB | 0x9B => KeyAction::Backward,  // S или Ы
            b'a' | b'A' | 0xE4 | 0x94 => KeyAction::Left,      // A или Ф
            b'd' | b'D' | 0xA2 | 0x82 => KeyAction::Right,     // D или В
            b'q' | b'Q' | 0xA9 | 0x89 => KeyAction::TurnLeft,  // Q или Й
            b'e' | b'E' | 0xE3 | 0x93 => KeyAction::TurnRight, // E или У
            b'o' | b'O' | 0xE9 | 0x99 => KeyAction::OpenDoor,  // O или Щ
            27 => KeyAction::Quit,                             // Клавиша Esc
            _ => KeyAction::Unknown,
        }
    }
}

fn main() {
    let mut world = World::new();
    let mut status_msg = String::from("Добро пожаловать в лабиринт!");

    // Альтернативный экран + скрытие мигающего курсора
    print!("\x1b[?1049h\x1b[?25l");
    let _ = io::stdout().flush();

    loop {
        print!("\x1b[H\x1b[J");
        render::draw(&world, &status_msg);
        let _ = io::stdout().flush();

        status_msg.clear();

        let won = match read_key() {
            KeyAction::Forward => handle_move(&mut world, Movement::Forward, &mut status_msg),
            KeyAction::Backward => handle_move(&mut world, Movement::Backward, &mut status_msg),
            KeyAction::Left => handle_move(&mut world, Movement::Left, &mut status_msg),
            KeyAction::Right => handle_move(&mut world, Movement::Right, &mut status_msg),
            KeyAction::TurnLeft => {
                world.turn_left();
                status_msg = "Вы повернулись налево.".to_string();
                false
            }
            KeyAction::TurnRight => {
                world.turn_right();
                status_msg = "Вы повернулись направо.".to_string();
                false
            }
            KeyAction::OpenDoor => {
                status_msg = match world.open_door() {
                    DoorResult::Opened => "\x1b[92mДверь открыта!\x1b[0m".to_string(),
                    DoorResult::NotInFront => "Перед вами нет закрытой двери.".to_string(),
                    DoorResult::NoKey => "\x1b[91mДверь заперта! Сначала найдите ключ [K].\x1b[0m".to_string(),
                };
                false
            }
            KeyAction::Quit => break,
            KeyAction::Unknown => false,
        };

        if won {
            print!("\x1b[H\x1b[J");
            render::draw(&world, "\x1b[92mПОБЕДА! Вы нашли выход! Нажмите ESC или ENTER для выхода\x1b[0m");
            let _ = io::stdout().flush();

            loop {
                let code = unsafe { _getch() };
                if code == 27 || code == 13 {
                    break;
                }
            }
            break;
        }
    }

    // Возвращаем курсор и обычный экран терминала
    print!("\x1b[?25h\x1b[?1049l");
    let _ = io::stdout().flush();
}

fn handle_move(world: &mut World, movement: Movement, status_msg: &mut String) -> bool {
    match world.move_player(movement) {
        MoveResult::Moved => {
            *status_msg = "Вы продвинулись.".to_string();
            false
        }
        MoveResult::Blocked => {
            *status_msg = "Стена лабиринта. Путь заблокирован.".to_string();
            false
        }
        MoveResult::DoorClosed => {
            *status_msg = "\x1b[96mДверь закрыта. Нажмите O, чтобы открыть.\x1b[0m".to_string();
            false
        }
        MoveResult::Won => true,
    }
}
