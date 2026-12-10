use rand::Rng;

use crate::cell::{Cell, Neighbourhood, Rule};
use crate::error::Result;
use crate::grid::{EdgeMode, Grid};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Color {
    #[default]
    White,
    Black,
}

impl Color {
    fn flip(self) -> Self {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    fn turn_right(self) -> Self {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }

    fn turn_left(self) -> Self {
        match self {
            Direction::North => Direction::West,
            Direction::West => Direction::South,
            Direction::South => Direction::East,
            Direction::East => Direction::North,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AntCell {
    Empty(Color),
    WithAnt(Color, Direction),
}

impl Default for AntCell {
    fn default() -> Self {
        AntCell::Empty(Color::White)
    }
}

impl Cell for AntCell {
    fn to_char(&self) -> char {
        match self {
            AntCell::Empty(Color::White) => '.',
            AntCell::Empty(Color::Black) => '#',
            AntCell::WithAnt(Color::White, Direction::North) => '^',
            AntCell::WithAnt(Color::White, Direction::East) => '>',
            AntCell::WithAnt(Color::White, Direction::South) => 'v',
            AntCell::WithAnt(Color::White, Direction::West) => '<',
            AntCell::WithAnt(Color::Black, Direction::North) => 'N',
            AntCell::WithAnt(Color::Black, Direction::East) => 'E',
            AntCell::WithAnt(Color::Black, Direction::South) => 'S',
            AntCell::WithAnt(Color::Black, Direction::West) => 'W',
        }
    }

    fn from_char(ch: char) -> Option<Self> {
        match ch {
            '.' => Some(AntCell::Empty(Color::White)),
            '#' => Some(AntCell::Empty(Color::Black)),
            '^' => Some(AntCell::WithAnt(Color::White, Direction::North)),
            '>' => Some(AntCell::WithAnt(Color::White, Direction::East)),
            'v' => Some(AntCell::WithAnt(Color::White, Direction::South)),
            '<' => Some(AntCell::WithAnt(Color::White, Direction::West)),
            'N' => Some(AntCell::WithAnt(Color::Black, Direction::North)),
            'E' => Some(AntCell::WithAnt(Color::Black, Direction::East)),
            'S' => Some(AntCell::WithAnt(Color::Black, Direction::South)),
            'W' => Some(AntCell::WithAnt(Color::Black, Direction::West)),
            _ => None,
        }
    }

    fn ansi_color(&self) -> &'static str {
        match self {
            AntCell::Empty(Color::White) => "\x1b[97m",
            AntCell::Empty(Color::Black) => "\x1b[90m",
            AntCell::WithAnt(_, _) => "\x1b[91m",
        }
    }

    fn random<R: Rng>(rng: &mut R) -> Self {
        if rng.random_bool(0.5) {
            AntCell::Empty(Color::Black)
        } else {
            AntCell::Empty(Color::White)
        }
    }

    fn random_grid<R: Rng>(height: usize, width: usize,
        edge_mode: EdgeMode, rng: &mut R) -> Result<Grid<Self>> {
        let mut grid = Grid::new(height, width, edge_mode)?;
        for r in 0..height {
            for c in 0..width {
                grid.set(r, c, Self::random(rng))?;
            }
        }
        let dir = match rng.random_range(0..4u8) {
            0 => Direction::North,
            1 => Direction::East,
            2 => Direction::South,
            _ => Direction::West,
        };
        let center_color = match *grid.get(height / 2, width / 2)? {
            AntCell::Empty(color) | AntCell::WithAnt(color, _) => color,
        };
        grid.set(height / 2, width / 2, AntCell::WithAnt(center_color, dir))?;
        Ok(grid)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct LangtonsAnt;

fn incoming_ant(neighbours: &[AntCell]) -> Option<Direction> {
    let expected = [
        Direction::South,
        Direction::West,
        Direction::North,
        Direction::East,
    ];
    // .zip(expected) makes pairs of (neighbour, expected_direction) for each neighbour from neighbours
    for (neighbour, needed_dir) in neighbours.iter().zip(expected) {
        if let AntCell::WithAnt(color, dir) = *neighbour {
            let turned = match color {
                Color::White => dir.turn_right(),
                Color::Black => dir.turn_left(),
            };
            if turned == needed_dir {
                return Some(turned);
            }
        }
    }
    None
}

impl Rule<AntCell> for LangtonsAnt {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann
    }

    fn next_state(&self, current: &AntCell, neighbours: &[AntCell]) -> AntCell {
        let next_color = match *current {
            AntCell::Empty(color) => color,
            AntCell::WithAnt(color, _) => color.flip(),
        };
        match incoming_ant(neighbours) {
            Some(dir) => AntCell::WithAnt(next_color, dir),
            None => AntCell::Empty(next_color),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{EdgeMode, Grid};

    #[test]
    fn cell_char_round_trip() {
        assert_eq!(AntCell::default(), AntCell::Empty(Color::White));
        for ch in ['.', '#', '^', '>', 'v', '<', 'N', 'E', 'S', 'W'] {
            let cell = AntCell::from_char(ch).unwrap();
            assert_eq!(cell.to_char(), ch);
        }
        assert_eq!(AntCell::from_char('?'), None);
    }

    #[test]
    fn ant_turns_right_on_white_and_left_on_black() {
        let mut grid = Grid::new(3, 3, EdgeMode::Dead).unwrap();
        grid.set(1, 1, AntCell::WithAnt(Color::White, Direction::North))
            .unwrap();

        let s1 = grid.step(&LangtonsAnt);
        assert_eq!(s1.to_string(), "...\n.#>\n...");
        let s2 = s1.step(&LangtonsAnt);
        assert_eq!(s2.to_string(), "...\n.##\n..v");
        let s3 = s2.step(&LangtonsAnt);
        assert_eq!(s3.to_string(), "...\n.##\n.<#");
        let s4 = s3.step(&LangtonsAnt);
        assert_eq!(s4.to_string(), "...\n.N#\n.##");
        let s5 = s4.step(&LangtonsAnt);
        assert_eq!(s5.to_string(), "...\n<.#\n.##");
    }

    #[test]
    fn ant_disappears_in_dead_mode_and_wraps_in_wrap_mode() {
        let mut dead = Grid::new(3, 3, EdgeMode::Dead).unwrap();
        let mut wrap = Grid::new(3, 3, EdgeMode::Wrap).unwrap();
        dead.set(0, 2, AntCell::WithAnt(Color::White, Direction::North))
            .unwrap();
        wrap.set(0, 2, AntCell::WithAnt(Color::White, Direction::North))
            .unwrap();

        assert_eq!(dead.step(&LangtonsAnt).to_string(), "..#\n...\n...");
        assert_eq!(wrap.step(&LangtonsAnt).to_string(), ">.#\n...\n...");
    }

    #[test]
    fn random_grid_places_single_ant_at_center() {
        let grid = Grid::<AntCell>::random(5, 5, EdgeMode::Dead).unwrap();
        for r in 0..5 {
            for c in 0..5 {
                let cell = grid.get(r, c).unwrap();
                if (r, c) == (2, 2) {
                    assert!(matches!(cell, AntCell::WithAnt(_, _)));
                } else {
                    assert!(matches!(cell, AntCell::Empty(_)));
                }
            }
        }
    }

    #[test]
    fn colored_display_uses_consistent_ant_color() {
        let mut grid = Grid::new(1, 4, EdgeMode::Dead).unwrap();
        grid.set(0, 1, AntCell::Empty(Color::Black)).unwrap();
        grid.set(0, 2, AntCell::WithAnt(Color::White, Direction::North))
            .unwrap();
        grid.set(0, 3, AntCell::WithAnt(Color::Black, Direction::North))
            .unwrap();
        let colored = grid.display_colored();
        assert!(colored.contains("\x1b[97m.\x1b[0m"));
        assert!(colored.contains("\x1b[90m#\x1b[0m"));
        assert!(colored.contains("\x1b[91m^\x1b[0m"));
        assert!(colored.contains("\x1b[91mN\x1b[0m"));
    }
}
