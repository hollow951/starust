use std::fmt::Write;
use std::io::{self, Stdout, Write as OtherWrite};
use rand::{Rng, thread_rng};
use crossterm::terminal::{Clear, ClearType};
use crate::{execute, stdout};

#[derive(Debug, Clone)]
pub struct Character {
    pub name: String,
    pub hp: i32,
    pub attack: i32,
    pub position: (i32, i32),
    pub skills: Vec<Skill>,
}

#[derive(Debug, Clone)]
pub struct Skill {
    pub name: String,
    pub power: i32,
}

impl Character {
    pub fn new(name: &str, hp: i32, attack: i32, position: (i32, i32)) -> Self {
        Self {
            name: name.to_string(),
            hp,
            attack,
            position,
            skills: vec![Skill {
                name: "Heal".to_string(),
                power: 5,
            }],
        }
    }

    pub fn move_by(&mut self, dx: i32, dy: i32, map: &crate::map::Map) {
        let new_pos = (self.position.0 + dx, self.position.1 + dy);
        if map.is_walkable(new_pos) {
            self.position = new_pos;
        }
    }

    pub fn increase_hp(&mut self, amount: i32) {
        self.hp += amount;
    }

    pub fn increase_power(&mut self, amount: i32) {
        self.attack += amount;
    }

    pub fn gain_enemy_reward(&mut self, log: &mut Stdout) {
        let mut rng = thread_rng();

        let possible_skills = vec![
            ("Quick Strike", -10, 0.4), 
            ("Power Slash", -15, 0.3),  
            ("Ice Spike", -12, 0.2),    
            ("Heal", 8, 0.1),           
        ];

        match rng.gen_range(0..3) {
            0 => {
                self.increase_power(2);
                writeln!(log, "🏆 Enemy defeated! Power +2").unwrap();
            }
            1 => {
                self.increase_hp(10);
                writeln!(log, "🏆 Enemy defeated! HP +10").unwrap();
            }
            _ => {
                let roll: f64 = rng.r#gen();
                let mut cumulative = 0.0;

                let mut dropped_skill: Option<(&str, i32)> = None;
                for (name, power, chance) in possible_skills {
                    cumulative += chance;
                    if roll <= cumulative {
                        dropped_skill = Some((name, power));
                        break;
                    }
                }

                if let Some((name, power)) = dropped_skill {
                    self.add_skill(name, power);
                    writeln!(log, "🏆 Enemy defeated!").unwrap();
                } else {
                    writeln!(log, "🏆 Enemy defeated! But no skill dropped.").unwrap();
                }
            }
        }
        let _ = io::stdin().read_line(&mut String::new());
        execute!(log, Clear(ClearType::All));
    }

    pub fn add_skill(&mut self, name: &str, power: i32) {
        // Check if player already has the skill
        if let Some(skill) = self.skills.iter_mut().find(|s| s.name == name) {
            // Upgrade power if already exists
            skill.power += power;
            println!("🔼 {} upgraded! Power is now {}", skill.name, skill.power.abs());
        } else {
            // Otherwise add new skill
            self.skills.push(Skill {
                name: name.to_string(),
                power,
            });
            println!("✨ New skill learned: {} (power: {})", name, power.abs());
        }
    }


}
