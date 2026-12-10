use rand::Rng;

use crate::error::Result;
use crate::grid::{EdgeMode, Grid};

pub const ANSI_RESET: &str = "\x1b[0m";

pub trait Cell: Clone + PartialEq + Default {
    fn to_char(&self) -> char;

    fn from_char(ch: char) -> Option<Self>;

    fn ansi_color(&self) -> &'static str {
        ""
    }

    fn random<R: Rng>(rng: &mut R) -> Self;

    fn random_grid<R: Rng>(height: usize, width: usize, 
        edge_mode: EdgeMode, rng: &mut R) -> Result<Grid<Self>> {
        let mut grid = Grid::new(height, width, edge_mode)?;
        for r in 0..height {
            for c in 0..width {
                grid.set(r, c, Self::random(rng))?;
            }
        }
        Ok(grid)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Neighbourhood {
    Moore,
    VonNeumann,
}

const MOORE_OFFSETS: [(isize, isize); 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
    (1, 0),
    (1, -1),
    (0, -1),
];

const VON_NEUMANN_OFFSETS: [(isize, isize); 4] = [
    (-1, 0),
    (0, 1),
    (1, 0),
    (0, -1),
];

impl Neighbourhood {
    pub fn offsets(&self) -> &'static [(isize, isize)] {
        match self {
            Neighbourhood::Moore => &MOORE_OFFSETS,
            Neighbourhood::VonNeumann => &VON_NEUMANN_OFFSETS,
        }
    }
}

/// Neighbor order in `next_state`(clockwise, `(d_row, d_col)`):
/// Moore = [NW, N, NE, E, SE, S, SW, W], VonNeumann = [N, E, S, W].
pub trait Rule<C: Cell> {
    fn neighbourhood(&self) -> Neighbourhood;

    fn next_state(&self, current: &C, neighbours: &[C]) -> C;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, PartialEq, Default)]
    enum DummyCell {
        #[default]
        Empty,
        Filled,
    }

    impl Cell for DummyCell {
        fn to_char(&self) -> char {
            match self {
                DummyCell::Empty => '.',
                DummyCell::Filled => '#',
            }
        }

        fn from_char(ch: char) -> Option<Self> {
            match ch {
                '.' => Some(DummyCell::Empty),
                '#' => Some(DummyCell::Filled),
                _ => None,
            }
        }

        fn random<R: Rng>(rng: &mut R) -> Self {
            if rng.random_bool(0.5) {
                DummyCell::Filled
            } else {
                DummyCell::Empty
            }
        }
    }

    #[test]
    fn cell_round_trip_and_default() {
        assert_eq!(DummyCell::default(), DummyCell::Empty);
        assert_eq!(DummyCell::Empty.to_char(), '.');
        assert_eq!(DummyCell::Filled.to_char(), '#');
        assert_eq!(DummyCell::from_char('.'), Some(DummyCell::Empty));
        assert_eq!(DummyCell::from_char('#'), Some(DummyCell::Filled));
        assert_eq!(DummyCell::from_char('?'), None);
    }

    struct DummyRule;

    impl Rule<DummyCell> for DummyRule {
        fn neighbourhood(&self) -> Neighbourhood {
            Neighbourhood::VonNeumann
        }

        fn next_state(&self, current: &DummyCell, neighbours: &[DummyCell]) -> DummyCell {
            if *current == DummyCell::Empty && neighbours.contains(&DummyCell::Filled) {
                DummyCell::Filled
            } else {
                DummyCell::Empty
            }
        }
    }

    #[test]
    fn moore_and_von_neumann_offsets() {
        let moore = Neighbourhood::Moore.offsets();
        assert_eq!(moore.len(), 8);
        assert!(!moore.contains(&(0, 0)));
        assert_eq!(moore[0], (-1, -1));
        assert_eq!(moore[7], (0, -1));

        let vn = Neighbourhood::VonNeumann.offsets();
        assert_eq!(vn, &[(-1, 0), (0, 1), (1, 0), (0, -1)]);
    }

    #[test]
    fn offsets_are_unique_and_symmetric() {
        for neighbourhood in [Neighbourhood::Moore, Neighbourhood::VonNeumann] {
            let offsets = neighbourhood.offsets();
            let (sum_r, sum_c) = offsets
                .iter()
                .fold((0, 0), |(sr, sc), &(dr, dc)| (sr + dr, sc + dc));
            assert_eq!((sum_r, sum_c), (0, 0));

            let unique: std::collections::HashSet<_> = offsets.iter().collect();
            assert_eq!(unique.len(), offsets.len());
        }
    }

    #[test]
    fn rule_computes_next_state() {
        let rule = DummyRule;
        assert_eq!(rule.neighbourhood(), Neighbourhood::VonNeumann);
        let neighbours = [
            DummyCell::Empty,
            DummyCell::Filled,
            DummyCell::Empty,
            DummyCell::Empty,
        ];
        assert_eq!(
            rule.next_state(&DummyCell::Empty, &neighbours),
            DummyCell::Filled
        );
        assert_eq!(
            rule.next_state(&DummyCell::Filled, &neighbours),
            DummyCell::Empty
        );
    }
}
