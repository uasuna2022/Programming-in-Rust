use rand::Rng;

use crate::cell::{Cell, Neighbourhood, Rule};
use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LifeCell {
    #[default]
    Dead,
    Alive,
}

impl Cell for LifeCell {
    fn to_char(&self) -> char {
        match self {
            LifeCell::Dead => '.',
            LifeCell::Alive => '#',
        }
    }

    fn from_char(ch: char) -> Option<Self> {
        match ch {
            '.' => Some(LifeCell::Dead),
            '#' => Some(LifeCell::Alive),
            _ => None,
        }
    }

    fn ansi_color(&self) -> &'static str {
        match self {
            LifeCell::Dead => "\x1b[90m",
            LifeCell::Alive => "\x1b[92m",
        }
    }

    fn random<R: Rng>(rng: &mut R) -> Self {
        if rng.random_bool(0.25) {
            LifeCell::Alive
        } else {
            LifeCell::Dead
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct GameOfLife;

impl Rule<LifeCell> for GameOfLife {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, current: &LifeCell, neighbours: &[LifeCell]) -> LifeCell {
        let alive = neighbours.iter().filter(|c| **c == LifeCell::Alive).count();
        match (current, alive) {
            (LifeCell::Dead, 3) | (LifeCell::Alive, 2 | 3) => LifeCell::Alive,
            _ => LifeCell::Dead,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LifeLike {
    birth: [bool; 9],
    survive: [bool; 9],
}

fn parse_counts(digits: &str, full_spec: &str) -> Result<[bool; 9]> {
    let mut table = [false; 9];
    for ch in digits.chars() {
        match ch {
            '0'..='8' => table[(ch as u8 - b'0') as usize] = true,
            _ => return Err(Error::InvalidRuleString(full_spec.to_string())),
        }
    }
    Ok(table)
}

impl LifeLike {
    pub fn parse(spec: &str) -> Result<Self> {
        let (b_part, s_part) = match spec.split_once('/') {
            Some(parts) => parts,
            None => return Err(Error::InvalidRuleString(spec.to_string())),
        };
        let b_digits = match b_part.strip_prefix(['B', 'b']) {
            Some(rest) => rest,
            None => return Err(Error::InvalidRuleString(spec.to_string())),
        };
        let s_digits = match s_part.strip_prefix(['S', 's']) {
            Some(rest) => rest,
            None => return Err(Error::InvalidRuleString(spec.to_string())),
        };
        Ok(Self {
            birth: parse_counts(b_digits, spec)?,
            survive: parse_counts(s_digits, spec)?,
        })
    }
}

impl Rule<LifeCell> for LifeLike {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, current: &LifeCell, neighbours: &[LifeCell]) -> LifeCell {
        let alive = neighbours.iter().filter(|c| **c == LifeCell::Alive).count();
        match current {
            LifeCell::Dead if self.birth[alive] => LifeCell::Alive,
            LifeCell::Alive if self.survive[alive] => LifeCell::Alive,
            _ => LifeCell::Dead,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{EdgeMode, Grid};

    #[test]
    fn cell_char_round_trip() {
        assert_eq!(LifeCell::default(), LifeCell::Dead);
        assert_eq!(LifeCell::Dead.to_char(), '.');
        assert_eq!(LifeCell::Alive.to_char(), '#');
        assert_eq!(LifeCell::from_char('.'), Some(LifeCell::Dead));
        assert_eq!(LifeCell::from_char('#'), Some(LifeCell::Alive));
        assert_eq!(LifeCell::from_char('x'), None);
    }

    #[test]
    fn blinker_oscillates_in_dead_mode() {
        let mut grid = Grid::new(3, 3, EdgeMode::Dead).unwrap();
        for col in 0..3 {
            grid.set(1, col, LifeCell::Alive).unwrap();
        }
        let step1 = grid.step(&GameOfLife);
        assert_eq!(step1.to_string(), ".#.\n.#.\n.#.");
        let step2 = step1.step(&GameOfLife);
        assert_eq!(step2.to_string(), "...\n###\n...");
    }

    #[test]
    fn border_blinker_differs_between_dead_and_wrap() {
        let mut dead = Grid::new(4, 4, EdgeMode::Dead).unwrap();
        let mut wrap = Grid::new(4, 4, EdgeMode::Wrap).unwrap();
        for col in 0..3 {
            dead.set(0, col, LifeCell::Alive).unwrap();
            wrap.set(0, col, LifeCell::Alive).unwrap();
        }
        assert_eq!(dead.step(&GameOfLife).to_string(), ".#..\n.#..\n....\n....");
        assert_eq!(wrap.step(&GameOfLife).to_string(), ".#..\n.#..\n....\n.#..");
    }

    #[test]
    fn colored_display_uses_library_ansi_codes() {
        let mut grid = Grid::new(1, 2, EdgeMode::Dead).unwrap();
        grid.set(0, 1, LifeCell::Alive).unwrap();
        let colored = grid.display_colored();
        assert!(colored.contains("\x1b[90m.\x1b[0m"));
        assert!(colored.contains("\x1b[92m#\x1b[0m"));
    }

    #[test]
    fn lifelike_parses_and_steps_life_highlife_and_seeds() {
        let life = LifeLike::parse("B3/S23").unwrap();
        let highlife = LifeLike::parse("B36/S23").unwrap();
        let seeds = LifeLike::parse("B2/S").unwrap();

        let mut six = [LifeCell::Dead; 8];
        for cell in six.iter_mut().take(6) {
            *cell = LifeCell::Alive;
        }
        assert_eq!(life.next_state(&LifeCell::Dead, &six), LifeCell::Dead);
        assert_eq!(highlife.next_state(&LifeCell::Dead, &six), LifeCell::Alive);

        let mut two = [LifeCell::Dead; 8];
        two[0] = LifeCell::Alive;
        two[1] = LifeCell::Alive;
        assert_eq!(seeds.next_state(&LifeCell::Dead, &two), LifeCell::Alive);
        assert_eq!(seeds.next_state(&LifeCell::Alive, &two), LifeCell::Dead);
    }

    #[test]
    fn lifelike_rejects_invalid_rule_strings() {
        for bad in ["", "B3", "3/23", "B9/S23", "B3/S2/1", "B3/X23", "B3a/S2"] {
            assert!(matches!(
                LifeLike::parse(bad),
                Err(Error::InvalidRuleString(_))
            ));
        }
    }
}
