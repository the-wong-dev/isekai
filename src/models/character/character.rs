use super::super::item::item::Item;
use super::race::Race;
use super::skill::Skill;
use super::stats::Stats;
use super::virtue::Virtue;

#[derive(Debug)]
pub struct Character {
    pub name: String,
    pub race: Race,
    pub stats: Stats,
    pub virtues: Vec<Virtue>,
    pub skills: Vec<Skill>,
    pub inventory: Vec<Item>,
    pub level: u32,
    pub score: i32,
}

#[allow(dead_code)]
impl Character {
    pub fn new(
        name: String,
        race: Race,
        stats: Stats,
        virtues: Vec<Virtue>,
        skills: Vec<Skill>,
        inventory: Vec<Item>,
        level: u32,
        score: i32,
    ) -> Self {
        Self {
            name,
            race,
            stats,
            virtues,
            skills,
            inventory,
            level,
            score,
        }
    }

    pub fn rebirth(&mut self) {
        if self.score >= 100 {
            self.level += 1;
        } else if self.score < 0 {
            if self.level > 1 {
                self.level -= 1;
            }
        }
        self.score = 0;
        self.stats.resources.health = 10;
        self.stats.resources.mana = 10;
        self.stats.resources.stamina = 10;
    }
}
