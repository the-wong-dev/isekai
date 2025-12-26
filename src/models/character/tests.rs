#[cfg(test)]
mod tests {
    use crate::models::character::character::Character;
    use crate::models::character::race::Race;
    use crate::models::character::stats::{Stats, Resources, Body, Reflexes, Soul, Mind, Social, Other};

    fn create_dummy_stats() -> Stats {
        Stats {
            resources: Resources { health: 5, mana: 5, stamina: 5 },
            body: Body { strength: 10, toughness: 10, endurance: 10 },
            reflexes: Reflexes { dexterity: 10, agility: 10, speed: 10 },
            soul: Soul { will: 10, perception: 10, spirit: 10 },
            mind: Mind { wit: 10, knowledge: 10, logic: 10, sanity: 10, faith: 10, morality: 10 },
            social: Social { charisma: 10, empathy: 10, charm: 10, honor: 10, reputation: 10, fame: 10, infamy: 10 },
            other: Other { luck: 10, fate: 10, destiny: 10 },
        }
    }

    #[test]
    fn test_rebirth_increases_level() {
        let mut character = Character::new(
            "Test".to_string(),
            Race::Human,
            create_dummy_stats(),
            vec![],
            vec![],
            vec![],
            1,
            150,
        );

        character.rebirth();

        assert_eq!(character.level, 2);
        assert_eq!(character.score, 0);
        assert_eq!(character.stats.resources.health, 10);
    }

    #[test]
    fn test_rebirth_decreases_level() {
        let mut character = Character::new(
            "Test".to_string(),
            Race::Human,
            create_dummy_stats(),
            vec![],
            vec![],
            vec![],
            2,
            -10,
        );

        character.rebirth();

        assert_eq!(character.level, 1);
        assert_eq!(character.score, 0);
        assert_eq!(character.stats.resources.health, 10);
    }

    #[test]
    fn test_rebirth_min_level() {
        let mut character = Character::new(
            "Test".to_string(),
            Race::Human,
            create_dummy_stats(),
            vec![],
            vec![],
            vec![],
            1,
            -10,
        );

        character.rebirth();

        assert_eq!(character.level, 1);
        assert_eq!(character.score, 0);
        assert_eq!(character.stats.resources.health, 10);
    }
}
