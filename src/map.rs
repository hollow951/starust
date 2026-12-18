use std::io::{Stdout, Write as OtherWrite};
use std::fmt::Write;
use rand::{Rng, seq::SliceRandom, thread_rng};
use crossterm::{ cursor::MoveTo, terminal::{Clear, ClearType},};
use crate::{Character, execute};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tile {
    Floor,
    Wall,
    Enemy,
    Chest,
    Boss,
}

pub struct Map {
    pub width: usize,
    pub height: usize,
    pub tiles: Vec<Vec<Tile>>,
    pub rooms: Vec<(usize, usize, usize, usize)>,
}

impl Map {
    pub fn new(width: usize, height: usize) -> Self {
        let mut tiles = vec![vec![Tile::Wall; width]; height];
        let mut map = Self { width, height, tiles, rooms: Vec::new() };

        let mut rng = thread_rng();

        // Generate rooms and corridors
        for _ in 0..15 {
            let w = rng.gen_range(6..14);
            let h = rng.gen_range(6..14);
            let x = rng.gen_range(1..width - w - 10);
            let y = rng.gen_range(1..height - h - 10);
            let corridor_width = rng.gen_range(3..=5);

            let new_room = (x, y, w, h);

            map.add_room(x, y, w, h);
            if let Some((px, py, pw, ph)) = map.rooms.last() {
                let (new_cx, new_cy) = (x + w / 2, y + h / 2);
                let (prev_cx, prev_cy) = (px + pw / 2, py + ph / 2);

                if rng.gen_bool(0.5) {
                    map.add_h_corridor(prev_cx, new_cx, prev_cy ,corridor_width);
                    map.add_v_corridor(prev_cy, new_cy, new_cx ,corridor_width);
                } else {
                    map.add_v_corridor(prev_cy, new_cy, prev_cx ,corridor_width);
                    map.add_h_corridor(prev_cx, new_cx, new_cy ,corridor_width);
                }
            }
            map.rooms.push(new_room);
        }

        // Get start position (so we avoid placing stuff there)
        let start_pos = map.get_start_pos();

        // Place enemies
        for _ in 0..5 {
            loop {
                let rx = rng.gen_range(1..width - 1);
                let ry = rng.gen_range(1..height - 1);
                if map.tiles[ry][rx] == Tile::Floor && (rx as i32, ry as i32) != start_pos {
                    map.tiles[ry][rx] = Tile::Enemy;
                    break;
                }
            }
        }

        // Place chests (1 per random room, excluding first & last room)
        let chest_rooms: Vec<_> = map.rooms.iter().skip(1).take(map.rooms.len().saturating_sub(2)).collect();
        for room in chest_rooms.choose_multiple(&mut rng, 2) { // pick up to 2 random rooms
            let (x, y, w, h) = **room;
            loop {
                let cx = rng.gen_range(x+1 .. x+w-1);
                let cy = rng.gen_range(y+1 .. y+h-1);
                if map.tiles[cy][cx] == Tile::Floor && (cx as i32, cy as i32) != start_pos {
                    map.tiles[cy][cx] = Tile::Chest;
                    break;
                }
            }
        }

        // Place boss in the last room
        if let Some((bx, by, bw, bh)) = map.rooms.last() {
            let boss_x = bx + bw / 2;
            let boss_y = by + bh / 2;
            map.tiles[boss_y][boss_x] = Tile::Boss;
        }

        map
    }

    pub fn get_start_pos(&self) -> (i32, i32) {
        if let Some((x, y, w, h)) = self.rooms.first() {
            let cx = x + w / 2;
            let cy = y + h / 2;
            (cx as i32, cy as i32)
        } else {
            (1, 1) // fallback if no room
        }
    }

    fn add_room(&mut self, x: usize, y: usize, w: usize, h: usize) {
        for j in y..(y + h) {
            for i in x..(x + w) {
                if i < self.width && j < self.height {
                    self.tiles[j][i] = Tile::Floor;
                }
            }
        }
    }

    fn add_h_corridor(&mut self, x1: usize, x2: usize, y: usize, width: usize) {
        let half = width as isize / 2;
        for x in x1.min(x2)..=x1.max(x2) {
            for dy in -half..=half {
                let ny = y as isize + dy;
                if ny >= 0 && ny < self.height as isize {
                    self.tiles[ny as usize][x] = Tile::Floor;
                }
            }
        }
    }

    fn add_v_corridor(&mut self, y1: usize, y2: usize, x: usize, width: usize) {
        let half = width as isize / 2;
        for y in y1.min(y2)..=y1.max(y2) {
            for dx in -half..=half {
                let nx = x as isize + dx;
                if nx >= 0 && nx < self.width as isize {
                    self.tiles[y][nx as usize] = Tile::Floor;
                }
            }
        }
    }

    pub fn get_tile(&self, pos: (i32, i32)) -> Tile {
        self.tiles[pos.1 as usize][pos.0 as usize]
    }

    pub fn is_walkable(&self, pos: (i32, i32)) -> bool {
        self.get_tile(pos) != Tile::Wall
    }

    pub fn open_chest(&mut self, pos: (i32, i32), player: &mut Character, log: &mut Stdout) -> bool {
        if self.get_tile(pos) == Tile::Chest {
            let mut rng = thread_rng();
            let skill_pool = vec![
                ("Fireball", -20),
                ("Explosion", -35),
                ("Ice Spike", -18),
                ("Holy Heal", 15),
            ];
            execute!(log, MoveTo(0, 21));
            execute!(log, Clear(ClearType::CurrentLine));
            execute!(log, MoveTo(0, 20));
            execute!(log, Clear(ClearType::CurrentLine));

            if rng.gen_bool(0.5) {
                if let Some((name, power)) = skill_pool.choose(&mut rng) {
                    player.add_skill(name, *power);
                    log.flush();
                }
            } else {
                if rng.gen_bool(0.5) {
                    player.increase_power(5);
                    writeln!(log, "🎁 You found a chest! Power increased by 5!").unwrap();
                } else {
                    player.increase_hp(20);
                    writeln!(log, "🎁 You found a chest! HP increased by 20!").unwrap();
                }
            }

            self.tiles[pos.1 as usize][pos.0 as usize] = Tile::Floor;
            return true;
        }
        false
    }
}
