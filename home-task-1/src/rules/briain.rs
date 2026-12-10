use rand::Rng;

use crate::cell::{Rule, Neighbourhood, Cell};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BriainCell {
    #[default]
    Off,
    On, 
    Dying,
}

impl Cell for BriainCell {
    fn from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(BriainCell::Off),
            '#' => Some(BriainCell::On),
            'o' => Some(BriainCell::Dying),
            _ => None, 
        }
    }

    fn to_char(&self) -> char {
        match self {
            BriainCell::On => '#',
            BriainCell::Off => '.',
            BriainCell::Dying => 'o',
        }
    }

    fn ansi_color(&self) -> &'static str {
        match self {
            BriainCell::Off => "\x1b[90m",
            BriainCell::On => "\x1b[96m",
            BriainCell::Dying => "\x1b[93m",
        }
    }

    fn random<R: Rng>(rng: &mut R) -> Self {
        match rng.random_range(0..100u8) {
            0..25 => BriainCell::On,
            25..35 => BriainCell::Dying,
            _ => BriainCell::Off,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Briain;

impl Rule<BriainCell> for Briain {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, current: &BriainCell, neighbours: &[BriainCell]) -> BriainCell {
        let on_count = neighbours.iter()
            .filter(|c| **c == BriainCell::On).count();
        match (current, on_count) {
            (BriainCell::Off, 2) => BriainCell::On,
            (BriainCell::Dying, _) => BriainCell::Off,
            (BriainCell::On, _) => BriainCell::Dying,
            _ => BriainCell::Off,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{EdgeMode, Grid};

    #[test]
    fn cell_char_round_trip() {
        assert_eq!(BriainCell::default(), BriainCell::Off);
        assert_eq!(BriainCell::Off.to_char(), '.');
        assert_eq!(BriainCell::On.to_char(), '#');
        assert_eq!(BriainCell::Dying.to_char(), 'o');
        assert_eq!(BriainCell::from_char('.'), Some(BriainCell::Off));
        assert_eq!(BriainCell::from_char('#'), Some(BriainCell::On));
        assert_eq!(BriainCell::from_char('o'), Some(BriainCell::Dying));
        assert_eq!(BriainCell::from_char('x'), None);
    }

    #[test]
    fn dying_neighbors_do_not_activate_off_cell() {
        let mut neighbours = [BriainCell::Off; 8];
        neighbours[0] = BriainCell::Dying;
        neighbours[1] = BriainCell::Dying;
        assert_eq!(
            Briain.next_state(&BriainCell::Off, &neighbours),
            BriainCell::Off
        );

        neighbours[0] = BriainCell::On;
        neighbours[1] = BriainCell::On;
        assert_eq!(
            Briain.next_state(&BriainCell::Off, &neighbours),
            BriainCell::On
        );
    }

    #[test]
    fn evolves_correctly_in_dead_and_wrap_modes() {
        let mut dead = Grid::new(4, 4, EdgeMode::Dead).unwrap();
        let mut wrap = Grid::new(4, 4, EdgeMode::Wrap).unwrap();
        for col in 1..=2 {
            dead.set(0, col, BriainCell::On).unwrap();
            wrap.set(0, col, BriainCell::On).unwrap();
        }

        let dead1 = dead.step(&Briain);
        assert_eq!(dead1.to_string(), ".oo.\n.##.\n....\n....");
        let dead2 = dead1.step(&Briain);
        assert_eq!(dead2.to_string(), "....\n.oo.\n.##.\n....");

        let wrap1 = wrap.step(&Briain);
        assert_eq!(wrap1.to_string(), ".oo.\n.##.\n....\n.##.");
    }

    #[test]
    fn colored_display_uses_library_ansi_codes() {
        let mut grid = Grid::new(1, 3, EdgeMode::Dead).unwrap();
        grid.set(0, 1, BriainCell::On).unwrap();
        grid.set(0, 2, BriainCell::Dying).unwrap();
        let colored = grid.display_colored();
        assert!(colored.contains("\x1b[90m.\x1b[0m"));
        assert!(colored.contains("\x1b[96m#\x1b[0m"));
        assert!(colored.contains("\x1b[93mo\x1b[0m"));
    }
}
