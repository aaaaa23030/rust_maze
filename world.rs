const MAP_WIDTH: usize = 15;
const MAP_HEIGHT: usize = 16;


#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Floor,
    Wall,
    Door,
    Exit,
    Key,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

impl Position {
    fn offset(self, (dx, dy): (isize, isize)) -> Option<Self> {
        let x = self.x as isize + dx;
        let y = self.y as isize + dy;

        if x < 0 || y < 0 || x >= MAP_WIDTH as isize || y >= MAP_HEIGHT as isize {
            return None;
        }

        Some(Self { x: x as usize, y: y as usize })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    South,
    East,
    North,
    West,
}

impl Direction {
    pub fn forward_offset(self) -> (isize, isize) {
        match self {
            Self::South => (0, 1),
            Self::East => (1, 0),
            Self::North => (0, -1),
            Self::West => (-1, 0),
        }
    }

    pub fn right_offset(self) -> (isize, isize) {
        match self {
            Self::South => (-1, 0),
            Self::East => (0, 1),
            Self::North => (1, 0),
            Self::West => (0, -1),
        }
    }

    pub fn turn_left(self) -> Self {
        match self {
            Self::South => Self::East,
            Self::East => Self::North,
            Self::North => Self::West,
            Self::West => Self::South,
        }
    }

    pub fn turn_right(self) -> Self {
        match self {
            Self::South => Self::West,
            Self::West => Self::North,
            Self::North => Self::East,
            Self::East => Self::South,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Movement {
    Forward,
    Backward,
    Left,
    Right,
}

impl Movement {
    fn offset(self, direction: Direction) -> (isize, isize) {
        let (forward_x, forward_y) = direction.forward_offset();
        let (right_x, right_y) = direction.right_offset();

        match self {
            Self::Forward => (forward_x, forward_y),
            Self::Backward => (-forward_x, -forward_y),
            Self::Left => (-right_x, -right_y),
            Self::Right => (right_x, right_y),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveResult {
    Moved,
    Blocked,
    DoorClosed,
    Won,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoorResult {
    Opened,
    NoKey,
    NotInFront,
}

pub struct Player {
    pub position: Position,
    pub direction: Direction,
    pub has_key: bool,
}

impl Player {
    fn new() -> Self {
        Self {
            position: Position { x: 1, y: 1 },
            direction: Direction::South,
            has_key: false,
        }
    }
}

pub struct World {
    grid: [[Tile; MAP_WIDTH]; MAP_HEIGHT],
    player: Player,
    explored: [[bool; MAP_WIDTH]; MAP_HEIGHT],
}

impl World {
    pub fn new() -> Self {
        let mut world = Self {
            grid: generate_map(),
            player: Player::new(),
            explored: [[false; MAP_WIDTH]; MAP_HEIGHT],
        };
        world.reveal_fog();
        world
    }

    pub fn player(&self) -> &Player {
        &self.player
    }

    pub fn is_door_opened(&self) -> bool {
        !self.grid.iter().any(|row| row.contains(&Tile::Door))
    }

    pub fn tile_at(&self, x: usize, y: usize) -> Option<Tile> {
        self.grid.get(y).and_then(|row| row.get(x)).copied()
    }

    pub fn turn_left(&mut self) {
        self.player.direction = self.player.direction.turn_left();
    }

    pub fn turn_right(&mut self) {
        self.player.direction = self.player.direction.turn_right();
    }

    pub fn move_player(&mut self, movement: Movement) -> MoveResult {
        let offset = movement.offset(self.player.direction);
        let Some(target) = self.player.position.offset(offset) else {
            return MoveResult::Blocked;
        };

        match self.tile_at(target.x, target.y) {
            Some(Tile::Floor) => {
                self.player.position = target;
                self.reveal_fog();
                MoveResult::Moved
            }
            Some(Tile::Key) => {
                self.player.position = target;
                self.player.has_key = true;
                self.grid[target.y][target.x] = Tile::Floor; // Убираем ключ с пола
                self.reveal_fog();
                MoveResult::Moved
            }
            Some(Tile::Exit) => {
                self.player.position = target;
                self.reveal_fog();
                MoveResult::Won
            }
            Some(Tile::Door) => MoveResult::DoorClosed,
            Some(Tile::Wall) | None => MoveResult::Blocked,
        }
    }

    pub fn open_door(&mut self) -> DoorResult {
        let offset = self.player.direction.forward_offset();
        let Some(target) = self.player.position.offset(offset) else {
            return DoorResult::NotInFront;
        };

        if self.tile_at(target.x, target.y) != Some(Tile::Door) {
            return DoorResult::NotInFront;
        }

        if !self.player.has_key {
            return DoorResult::NoKey;
        }

        self.grid[target.y][target.x] = Tile::Floor;
        DoorResult::Opened
    }

    fn reveal_fog(&mut self) {
        let px = self.player.position.x;
        let py = self.player.position.y;

        let min_y = py.saturating_sub(1);
        let max_y = (py + 1).min(MAP_HEIGHT - 1);
        let min_x = px.saturating_sub(1);
        let max_x = (px + 1).min(MAP_WIDTH - 1);

        for y in min_y..=max_y {
            for x in min_x..=max_x {
                self.explored[y][x] = true;
            }
        }
    }

    pub fn minimap_rows(&self) -> Vec<String> {
        let mut rows = Vec::with_capacity(MAP_HEIGHT);
        let px = self.player.position.x;
        let py = self.player.position.y;

        let player_str = match self.player.direction {
            Direction::North => "\x1b[92m ▲\x1b[0m",
            Direction::South => "\x1b[92m ▼\x1b[0m",
            Direction::West => "\x1b[92m ◄\x1b[0m",
            Direction::East => "\x1b[92m ►\x1b[0m",
        };

        for y in 0..MAP_HEIGHT {
            let mut line = String::with_capacity(MAP_WIDTH * 10);
            for x in 0..MAP_WIDTH {
                if x == px && y == py {
                    line.push_str(player_str);
                } else if self.grid[y][x] == Tile::Key {
                    line.push_str("\x1b[93mK \x1b[0m"); // Желтый ключ
                } else if self.explored[y][x] {
                    let cell = match self.grid[y][x] {
                        Tile::Wall => "██",
                        Tile::Floor => "  ",
                        Tile::Door => "\x1b[96m[]\x1b[0m", // Голубая дверь
                        Tile::Exit => "\x1b[92mEX\x1b[0m", // Зеленый выход
                        Tile::Key => "\x1b[93mK \x1b[0m",
                    };
                    line.push_str(cell);
                } else {
                    line.push_str("\x1b[36m· \x1b[0m");
                }

            }
            rows.push(line);
        }

        rows
    }
}

struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    fn new() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(123456789);
        Self { state: nanos ^ 0x5DEECE66D }
    }

    fn next_usize(&mut self, upper: usize) -> usize {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        (self.state as usize) % upper
    }
}

fn generate_map() -> [[Tile; MAP_WIDTH]; MAP_HEIGHT] {
    let mut grid = [[Tile::Wall; MAP_WIDTH]; MAP_HEIGHT];
    let mut rng = SimpleRng::new();

    // 1. Строим лабиринт в верхней части 15x15 (строки y от 0 до 14)
    let maze_h = MAP_HEIGHT - 1;
    let mut stack = vec![(1usize, 1usize)];
    grid[1][1] = Tile::Floor;

    while let Some(&(cx, cy)) = stack.last() {
        let mut neighbors = Vec::new();
        let dirs: [(isize, isize); 4] = [(0, -2), (2, 0), (0, 2), (-2, 0)];

        for (dx, dy) in dirs {
            let nx = cx as isize + dx;
            let ny = cy as isize + dy;

            if nx > 0
                && ny > 0
                && nx < (MAP_WIDTH - 1) as isize
                && ny < (maze_h - 1) as isize
            {
                let (ux, uy) = (nx as usize, ny as usize);
                if grid[uy][ux] == Tile::Wall {
                    neighbors.push((
                        ux,
                        uy,
                        (cx as isize + dx / 2) as usize,
                        (cy as isize + dy / 2) as usize,
                    ));
                }
            }
        }

        if !neighbors.is_empty() {
            let idx = rng.next_usize(neighbors.len());
            let (nx, ny, wx, wy) = neighbors[idx];
            grid[wy][wx] = Tile::Floor;
            grid[ny][nx] = Tile::Floor;
            stack.push((nx, ny));
        } else {
            stack.pop();
        }
    }

    // 2. Считаем расстояния от старта (1, 1)
    let dist_from_start = compute_distances(&grid, (1, 1));

    // Ищем самую дальнюю клетку пола в нижнем коридоре (y = maze_h - 2, т.е. y = 13)
    let mut approach_x = MAP_WIDTH - 2;
    let mut best_dist = 0;
    let corridor_y = maze_h - 2;

    for x in 1..(MAP_WIDTH - 1) {
        if grid[corridor_y][x] == Tile::Floor && dist_from_start[corridor_y][x] >= best_dist {
            best_dist = dist_from_start[corridor_y][x];
            approach_x = x;
        }
    }

    // Врезаем дверь D прямо в нижнюю стену (y = 14) и ставим выход E за ней (y = 15)
    let door_pos = (approach_x, maze_h - 1);
    grid[door_pos.1][door_pos.0] = Tile::Door;
    grid[door_pos.1 + 1][door_pos.0] = Tile::Exit;

    // 3. Прячем ключ K в самый дальний тупик от двери
    let dist_from_door = compute_distances(&grid, (approach_x, corridor_y));
    let mut key_pos = (1, 3);
    let mut best_key_score = 0;

    for y in 1..(maze_h - 1) {
        for x in 1..(MAP_WIDTH - 1) {
            if grid[y][x] != Tile::Floor || (x == 1 && y == 1) || (x == approach_x && y == corridor_y) {
                continue;
            }
            let walls_around = [(0, 1), (0, -1), (1, 0), (-1, 0)]
                .iter()
                .filter(|&&(dx, dy)| {
                    grid[(y as isize + dy) as usize][(x as isize + dx) as usize] == Tile::Wall
                })
                .count();

            let score = dist_from_door[y][x] + if walls_around == 3 { 100 } else { 0 };
            if score > best_key_score {
                best_key_score = score;
                key_pos = (x, y);
            }
        }
    }

    grid[key_pos.1][key_pos.0] = Tile::Key;
    grid
}


fn compute_distances(grid: &[[Tile; MAP_WIDTH]; MAP_HEIGHT], start: (usize, usize)) -> [[usize; MAP_WIDTH]; MAP_HEIGHT] {
    let mut dist = [[usize::MAX; MAP_WIDTH]; MAP_HEIGHT];
    let mut queue = std::collections::VecDeque::new();

    dist[start.1][start.0] = 0;
    queue.push_back(start);

    while let Some((x, y)) = queue.pop_front() {
        let d = dist[y][x];
        for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx >= 0 && ny >= 0 && nx < MAP_WIDTH as isize && ny < MAP_HEIGHT as isize {
                let (ux, uy) = (nx as usize, ny as usize);
                if grid[uy][ux] != Tile::Wall && dist[uy][ux] == usize::MAX {
                    dist[uy][ux] = d + 1;
                    queue.push_back((ux, uy));
                }
            }
        }
    }
    dist
}