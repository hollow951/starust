mod entities;
mod map;
mod ui;
mod battle;

use crossterm::event::{self, Event, KeyCode};
use crossterm::terminal::{enable_raw_mode, disable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::execute;
use entities::{Character, Skill};
use map::{Map, Tile};
use std::io::{stdout, Write};
use std::io::Result;

#[derive(Debug, Clone, Copy)]
enum GameState {
    MapMode,
    BattleMode,
    GameOver,
    Victory,
}

fn main() -> Result<()> {
    let mut map = Map::new(150, 75);
    let mut player = Character::new("Rusty", 30, 5, map.get_start_pos());
    let mut state = GameState::MapMode;
    let mut enemy = None;
    let mut boss = None;
    let mut log = String::new();

    let mut stdout = stdout();

    loop {
        let mut choice = ui::main_menu(&mut stdout)?;
        match choice.as_str() {
            "Start Game" => {
                println!("Starting game...");

                loop {
                    execute!(stdout, EnterAlternateScreen)?;
                    match state {
                        GameState::MapMode => {
                            enable_raw_mode()?; 
                            ui::draw_camera_view(&mut stdout, &map, &player)?;
                            if event::poll(std::time::Duration::from_millis(200))? {
                                if let Event::Key(key) = event::read()? {
                                    match key.code {
                                        KeyCode::Char('w') => player.move_by(0, -1, &map),
                                        KeyCode::Char('s') => player.move_by(0, 1, &map),
                                        KeyCode::Char('a') => player.move_by(-1, 0, &map),
                                        KeyCode::Char('d') => player.move_by(1, 0, &map),
                                        KeyCode::Char('q') => break,
                                        _ => {}
                                    }
                                    // Check enemy encounter
                                    if map.get_tile(player.position) == Tile::Enemy {
                                        enemy = Some(Character::new("Goblin", 20, 3, (player.position)));
                                        state = GameState::BattleMode;
                                    }else if map.get_tile(player.position) == Tile::Boss {
                                        boss = Some(Character::new("Dragon", 100, 10, (player.position)));
                                        state = GameState::BattleMode;
                                    }else if map.get_tile(player.position) == Tile::Chest {
                                        map.open_chest(player.position, &mut player, &mut stdout);
                                    }
                                }
                            }
                            disable_raw_mode()?;
                        }
                        GameState::BattleMode => {
                            if let Some(mut foe) = enemy.take(){
                                let result = battle::battle_loop(&mut player, &mut foe, &mut stdout, &mut map)?;
                                match result.as_str() {
                                    "win" => state = GameState::MapMode,
                                    "lose" => state = GameState::GameOver,
                                    "run" => state = GameState::MapMode,
                                    _ => {}
                                }
                            }else if let Some(mut foe) = boss.take(){
                                let result = battle::battle_loop(&mut player, &mut foe, &mut stdout, &mut map)?;
                                match result.as_str() {
                                    "win" => state = GameState::Victory,
                                    "lose" => state = GameState::GameOver,
                                    "run" => state = GameState::MapMode,
                                    _ => {}
                                }
                            }else {
                                state = GameState::MapMode;
                            }
                        }
                        GameState::GameOver => {
                            ui::draw_game_over(&mut stdout)?;
                            if let Event::Key(key) = event::read()? {
                                match key.code {
                                    KeyCode::Enter => break,
                                    _ => {}
                                }
                            }
                        }
                        GameState::Victory => {
                            ui::draw_victory(&mut stdout)?;
                            if let Event::Key(key) = event::read()? {
                                match key.code {
                                    KeyCode::Enter => break,
                                    _ => {}
                                }
                            }
                        }
                    }
                }
                execute!(stdout, LeaveAlternateScreen)?;
                disable_raw_mode()?;
                return Ok(())
            }
            "Instructions" => {
                println!("Instructions:\n- Move with wasd keys\n- Press q to quit\n- Fight enemies(E) to get some rewards\n- Open chests(C) to get some skill or stats\n- Kill Dragon(D) to win the game!");
                'inst: loop {
                    if let Event::Key(key) = event::read()? {
                        if key.code == KeyCode::Enter {
                            break 'inst; // exit instructions
                        }
                    }
                }
                // maybe wait for key press before returning to menu
            }
            "Quit" => {
                println!("Goodbye!");
                break;
            }
            _ => {}
        }
    }

    return Ok(())
}