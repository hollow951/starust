use std::io::{self, Write, Stdout};
use crossterm::{cursor::MoveTo, terminal::{Clear, ClearType},};
use crate::{entities::Character, event, execute, stdout, Event, KeyCode, Map, Tile,};

pub fn battle_loop(player: &mut Character, enemy: &mut Character, stdout: &mut Stdout, map: &mut Map) -> io::Result<String> {
    let enemy_fullhp = enemy.hp;
    let player_fullhp = player.hp;

    loop {
        execute!(stdout, Clear(ClearType::All))?;
        execute!(stdout, MoveTo(0, 0))?;
        println!("================ BATTLE ================");
        println!("{} HP: {}/{}", player.name, player.hp, player_fullhp);
        println!("{} HP: {}/{}", enemy.name, enemy.hp, enemy_fullhp);
        println!("1. Attack");
        println!("2. Use Skill");
        println!("3. Run");

        print!("Choose action: ");
        io::stdout().flush()?;
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        match input.trim() {
            "1" => {
                enemy.hp -= player.attack;
                println!(
                    "You attacked {} for {} damage!",
                    enemy.name, player.attack
                );
            }
            "2" => {
                if player.skills.is_empty() {
                    println!("You don’t have any skills!");
                } else {
                    println!("Choose a skill:");
                    for (i, skill) in player.skills.iter().enumerate() {
                        println!("{}. {} (power: {})", i + 1, skill.name, skill.power);
                    }
                    print!("Enter skill number: ");
                    io::stdout().flush()?;
                    let mut skill_input = String::new();
                    io::stdin().read_line(&mut skill_input)?;

                    if let Ok(choice) = skill_input.trim().parse::<usize>() {
                        if let Some(skill) = player.skills.get(choice - 1) {
                            if skill.power > 0 {
                                player.hp += skill.power;
                                println!(
                                    "You used {} and healed {} HP!",
                                    skill.name, skill.power
                                );
                            } else {
                                enemy.hp += skill.power; // negative = damage
                                println!(
                                    "You used {} and dealt {} damage!",
                                    skill.name, -skill.power
                                );
                            }
                        } else {
                            println!("Invalid skill choice!");
                        }
                    } else {
                        println!("Invalid input!");
                    }
                }
            }
            "3" => {
                println!("You ran away!");
                return Ok("run".to_string());
            }
            _ => println!("Invalid choice!"),
        }

        // Enemy turn
        if enemy.hp > 0 {
            player.hp -= enemy.attack;
            println!("{} attacked you for {} damage!", enemy.name, enemy.attack);
            if let Event::Key(key) = event::read()? {
                if key.code != KeyCode::Enter {
                    loop {
                        if let Event::Key(k) = event::read()? {
                            if k.code == KeyCode::Enter {
                                break;
                            }
                        }
                    }
                }
            }
        }

        // Check win/lose
        if enemy.hp <= 0 {
            // remove enemy from map
            let (ex, ey) = enemy.position;
            map.tiles[ey as usize][ex as usize] = Tile::Floor;
            execute!(stdout, Clear(ClearType::All))?;
            execute!(stdout, MoveTo(0, 0))?;
            println!("You defeated {}!", enemy.name);
            if let Event::Key(key) = event::read()? {
                    match key.code {
                        KeyCode::Enter => {
                            player.hp = player_fullhp;
                            player.gain_enemy_reward(stdout);
                            return Ok("win".to_string());
                        },
                        _ => return Ok("win".to_string())
                    }
                }
        }
        if player.hp <= 0 {
            execute!(stdout, Clear(ClearType::All))?;
            execute!(stdout, MoveTo(0, 0))?;
            println!("You were defeated by {}!", enemy.name);
            if let Event::Key(key) = event::read()? {
                    match key.code {
                        KeyCode::Enter => return Ok("lose".to_string()),
                        _ => return Ok("lose".to_string())
                    }
                }
            
        }
    }
}
