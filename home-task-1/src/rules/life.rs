use rand::Rng;

use crate::cell::{Cell, Neighbourhood, Rule};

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
}
