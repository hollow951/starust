use crossterm::{cursor::MoveTo, execute, terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType}, event::{self, Event, KeyCode},};
use crossterm::cursor;
use std::io::{Stdout, Write};
use std::io::stdout;
use std::io::Result;
use crate::{entities::Character, map::{Map, Tile}};

pub fn draw_camera_view(stdout: &mut Stdout, map: &Map, player: &Character) -> Result<()>{

    let cam_width = 40;
    let cam_height = 20;


    // Calculate camera start position
    let start_x = (player.position.0 - cam_width / 2).max(0).min(map.width as i32 - cam_width as i32);
    let start_y = (player.position.1 - cam_height / 2).max(0).min(map.height as i32 - cam_height as i32);

    // Draw camera view
    for y in 0..cam_height {
        for x in 0..cam_width {
            let map_x = start_x + x as i32;
            let map_y = start_y + y as i32;

            let ch = if (map_x as i32, map_y as i32) == player.position {
                '@'
            } else {
                match map.tiles[map_y as usize][map_x as usize] {
                    Tile::Floor => '.',
                    Tile::Wall => '#',
                    Tile::Enemy => 'E',
                    Tile::Boss => 'D',
                    Tile::Chest => 'C',
                }
            };
            execute!(stdout, MoveTo(x as u16, y as u16))?;
            write!(stdout, "{}", ch)?;
        }
    }
    execute!(stdout, MoveTo(0,(cam_height).try_into().unwrap()))?;
    stdout.flush()?;
    Ok(())
}


pub fn draw_game_over(stdout: &mut Stdout) -> Result<()> {
    execute!(stdout, Clear(ClearType::All))?;
    execute!(stdout, MoveTo(10, 5))?;
    write!(stdout, "Game Over!")?;
    stdout.flush();
    Ok(())
}

pub fn draw_victory(stdout: &mut Stdout) -> Result<()> {
    execute!(stdout, Clear(ClearType::All))?;
    execute!(stdout, MoveTo(10, 5))?;
    write!(stdout, "Victory!")?;
    stdout.flush();
    Ok(())
}

pub fn main_menu(stdout: &mut Stdout) -> Result<String> {
    enable_raw_mode()?; // capture key presses without Enter
    let mut selected = 0;
    let options = vec!["Start Game", "Instructions", "Quit"];

    loop {
        execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, 0))?;
        writeln!(stdout, "==== STARUST ====")?;

        for (i, option) in options.iter().enumerate() {
            execute!(stdout, cursor::MoveTo(0, (i + 2) as u16))?;
            if i == selected {
                writeln!(stdout, "> {}", option)?;
            } else {
                writeln!(stdout, "  {}", option)?;
            }
        }
        stdout.flush()?;

        // wait for key input
        if let Event::Key(key_event) = event::read()? {
            match key_event.code {
                KeyCode::Up => {
                    if selected > 0 {
                        selected -= 1;
                    }
                }
                KeyCode::Down => {
                    if selected < options.len() - 1 {
                        selected += 1;
                    }
                }
                KeyCode::Enter => {
                    disable_raw_mode()?; // restore normal terminal
                    return Ok(options[selected].to_string());
                }
                KeyCode::Esc => {
                    disable_raw_mode()?;
                    return Ok("Quit".to_string());
                }
                _ => {}
            }
        }
    }
}