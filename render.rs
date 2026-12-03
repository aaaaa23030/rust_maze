use crate::doors;
use crate::keys;
use crate::walls::{self, H, W};
use crate::world::{Direction, Tile, World};

fn view_offset_to_map(dx: i32, dy: i32, direction: Direction) -> (i32, i32) {
    let (forward_x, forward_y) = direction.forward_offset();
    let (right_x, right_y) = direction.right_offset();

    (
        right_x as i32 * dx + forward_x as i32 * dy,
        right_y as i32 * dx + forward_y as i32 * dy,
    )
}

fn tile_at_view_offset(world: &World, dx: i32, dy: i32) -> Option<Tile> {
    let player = world.player();
    let (map_dx, map_dy) = view_offset_to_map(dx, dy, player.direction);
    let x = player.position.x as i32 + map_dx;
    let y = player.position.y as i32 + map_dy;

    if x < 0 || y < 0 {
        return None;
    }

    world.tile_at(x as usize, y as usize)
}

/// Считает реальную видимую длину строки, игнорируя ANSI-коды цвета
fn visible_len(s: &str) -> usize {
    let mut len = 0;
    let mut in_escape = false;
    for ch in s.chars() {
        if in_escape {
            if ch.is_ascii_alphabetic() {
                in_escape = false;
            }
        } else if ch == '\x1b' {
            in_escape = true;
        } else {
            len += 1;
        }
    }
    len
}

fn pad_right(s: &str, width: usize) -> String {
    let len = visible_len(s);
    if len >= width {
        s.to_string()
    } else {
        format!("{}{}", s, " ".repeat(width - len))
    }
}

pub fn draw(world: &World, status_msg: &str) {
    let mut screen = [[' '; W]; H];
    let mut colors: [[Option<&'static str>; W]; H] = [[None; W]; H];

    for wall_sprite in &walls::SPRITES {
        match tile_at_view_offset(world, wall_sprite.dx, wall_sprite.dy) {
            Some(Tile::Wall) => {
                draw_sprite(&mut screen, &mut colors, &wall_sprite.rows, None);
            }
            Some(Tile::Door) => {
                let rows = doors::sprite_for(
                    wall_sprite.dx,
                    wall_sprite.dy,
                    world.player().direction,
                )
                .unwrap_or(&wall_sprite.rows);
                draw_sprite(&mut screen, &mut colors, rows, Some("\x1b[96m")); // Голубая дверь
            }
            Some(Tile::Key) => {
                if let Some(rows) = keys::sprite_for(wall_sprite.dx, wall_sprite.dy) {
                    draw_sprite(&mut screen, &mut colors, rows, Some("\x1b[93m")); // Желтый ключ
                }
            }
            Some(Tile::Floor | Tile::Exit) | None => continue,
        }
    }

    let minimap_rows = world.minimap_rows();
    let player = world.player();

    let dir_name = match player.direction {
        Direction::North => "Север (▲)",
        Direction::South => "Юг (▼)",
        Direction::West => "Запад (◄)",
        Direction::East => "Восток (►)",
    };

    let key_status = if player.has_key {
        "Ключ: \x1b[93m[ЕСТЬ]\x1b[0m"
    } else {
        "Ключ: \x1b[90m[НЕТ]\x1b[0m"
    };

    let goal_text = if !player.has_key {
        "Цель: Найдите ключ \x1b[93m[K]\x1b[0m на карте"
    } else if !world.is_door_opened() {
        "Цель: Найдите дверь \x1b[96m[]\x1b[0m и откройте её (O)"
    } else {
        "Цель: Идите к выходу \x1b[92mEX\x1b[0m, чтобы победить!"
    };

    println!("╔══════════════════════════╦═════════════════════════════════╗");
    println!("║ W/S шаг │ A/D стрейф     ║ Q/E поворот │ O дверь │ ESC     ║");
    println!("╠══════════════════════════╬═════════════════════════════════╣");

    for line_idx in 0..16 {
        let left_part = if line_idx == 0 {
            format!("╔{}╗", "═".repeat(W))
        } else if line_idx <= H {
            let row_str = render_colored_row(&screen[line_idx - 1], &colors[line_idx - 1]);
            format!("║{}║", row_str)
        } else if line_idx == H + 1 {
            format!("╚{}╝", "═".repeat(W))
        } else if line_idx == 14 {
            pad_right(&format!(" {}", key_status), 26)
        } else {
            pad_right(&format!(" Курс: {}", dir_name), 26)
        };

        let map_row = minimap_rows.get(line_idx).map(|s| s.as_str()).unwrap_or("");
        let right_part = format!(" {}  ", map_row);

        println!("║{}║{}║", left_part, right_part);
    }

    println!("╠══════════════════════════╩═════════════════════════════════╣");
    println!("║ {} ║", pad_right(goal_text, 58));
    println!("║ {} ║", pad_right(&format!("> {}", status_msg), 58));
    println!("╚════════════════════════════════════════════════════════════╝");
}

fn draw_sprite(
    screen: &mut [[char; W]; H],
    colors: &mut [[Option<&'static str>; W]; H],
    rows: &[&str; H],
    color: Option<&'static str>,
) {
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if x < W && ch != '`' {
                screen[y][x] = ch;
                colors[y][x] = color;
            }
        }
    }
}

fn render_colored_row(chars: &[char; W], row_colors: &[Option<&'static str>; W]) -> String {
    let mut out = String::with_capacity(W * 4);
    for x in 0..W {
        if let Some(code) = row_colors[x] {
            out.push_str(code);
            out.push(chars[x]);
            out.push_str("\x1b[0m");
        } else {
            out.push(chars[x]);
        }
    }
    out
}
