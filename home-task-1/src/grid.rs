use std::fmt;

use crate::cell::{ANSI_RESET, Cell, Rule};
use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeMode {
    Dead,
    Wrap,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<C: Cell> {
    height: usize,
    width: usize,
    edge_mode: EdgeMode,
    cells: Vec<C>,
}

impl<C: Cell> Grid<C> {
    pub fn new(height: usize, width: usize, edge_mode: EdgeMode) -> Result<Self> {
        if height == 0 || width == 0 {
            return Err(Error::InvalidDimensions { height, width });
        }
        Ok(Self {
            height,
            width,
            edge_mode,
            cells: vec![C::default(); height * width],
        })
    }

    pub fn random(height: usize, width: usize, edge_mode: EdgeMode) -> Result<Self> {
        let mut rng = rand::rng();
        C::random_grid(height, width, edge_mode, &mut rng)
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn edge_mode(&self) -> EdgeMode {
        self.edge_mode
    }

    fn index(&self, row: usize, col: usize) -> Result<usize> {
        if row >= self.height || col >= self.width {
            return Err(Error::OutOfBounds {
                row,
                col,
                height: self.height,
                width: self.width,
            });
        }
        Ok(row * self.width + col)
    }

    pub fn get(&self, row: usize, col: usize) -> Result<&C> {
        let idx = self.index(row, col)?;
        Ok(&self.cells[idx])
    }

    pub fn set(&mut self, row: usize, col: usize, cell: C) -> Result<()> {
        let idx = self.index(row, col)?;
        self.cells[idx] = cell;
        Ok(())
    }

    fn neighbor_cell(&self, row: usize, col: usize, d_row: isize, d_col: isize) -> C {
        let r = row as isize + d_row;
        let c = col as isize + d_col;
        let (target_r, target_c) = match self.edge_mode {
            EdgeMode::Dead => {
                if r < 0 || c < 0 || r >= self.height as isize || c >= self.width as isize {
                    return C::default();
                }
                (r as usize, c as usize)
            }
            EdgeMode::Wrap => (
                r.rem_euclid(self.height as isize) as usize,
                c.rem_euclid(self.width as isize) as usize,
            ),
        };
        self.cells[target_r * self.width + target_c].clone()
    }

    pub fn step<R: Rule<C>>(&self, rule: &R) -> Self {
        let offsets = rule.neighbourhood().offsets();
        let mut next_cells = Vec::with_capacity(self.cells.len());
        let mut neighbours = Vec::with_capacity(offsets.len());

        for row in 0..self.height {
            for col in 0..self.width {
                neighbours.clear();
                for &(dr, dc) in offsets {
                    neighbours.push(self.neighbor_cell(row, col, dr, dc));
                }
                let current = &self.cells[row * self.width + col];
                next_cells.push(rule.next_state(current, &neighbours));
            }
        }

        Self {
            height: self.height,
            width: self.width,
            edge_mode: self.edge_mode,
            cells: next_cells,
        }
    }

    pub fn display_colored(&self) -> String {
        let mut out = String::new();
        for row in 0..self.height {
            for col in 0..self.width {
                let cell = &self.cells[row * self.width + col];
                let color = cell.ansi_color();
                if color.is_empty() {
                    out.push(cell.to_char());
                } else {
                    out.push_str(color);
                    out.push(cell.to_char());
                    out.push_str(ANSI_RESET);
                }
            }
            if row + 1 < self.height {
                out.push('\n');
            }
        }
        out
    }
}

impl<C: Cell> fmt::Display for Grid<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..self.height {
            for col in 0..self.width {
                let cell = &self.cells[row * self.width + col];
                write!(f, "{}", cell.to_char())?;
            }
            if row + 1 < self.height {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::Neighbourhood;

    #[derive(Debug, Clone, PartialEq, Default)]
    enum BitCell {
        #[default]
        Zero,
        One,
    }

    impl Cell for BitCell {
        fn to_char(&self) -> char {
            match self {
                BitCell::Zero => '.',
                BitCell::One => '#',
            }
        }

        fn from_char(ch: char) -> Option<Self> {
            match ch {
                '.' => Some(BitCell::Zero),
                '#' => Some(BitCell::One),
                _ => None,
            }
        }

        fn random<R: rand::Rng>(rng: &mut R) -> Self {
            if rng.random_bool(0.5) {
                BitCell::One
            } else {
                BitCell::Zero
            }
        }
    }

    struct ShiftEastRule;

    impl Rule<BitCell> for ShiftEastRule {
        fn neighbourhood(&self) -> Neighbourhood {
            Neighbourhood::VonNeumann
        }

        fn next_state(&self, _current: &BitCell, neighbours: &[BitCell]) -> BitCell {
            neighbours[3].clone()
        }
    }

    #[test]
    fn creates_grid_and_rejects_zero_dimensions() {
        let grid = Grid::<BitCell>::new(2, 3, EdgeMode::Dead).unwrap();
        assert_eq!(grid.height(), 2);
        assert_eq!(grid.width(), 3);
        assert_eq!(grid.edge_mode(), EdgeMode::Dead);
        assert!(matches!(
            Grid::<BitCell>::new(0, 3, EdgeMode::Dead),
            Err(Error::InvalidDimensions { .. })
        ));
        assert!(matches!(
            Grid::<BitCell>::new(2, 0, EdgeMode::Wrap),
            Err(Error::InvalidDimensions { .. })
        ));
    }

    #[test]
    fn get_and_set_within_and_outside_bounds() {
        let mut grid = Grid::<BitCell>::new(2, 2, EdgeMode::Dead).unwrap();
        assert_eq!(grid.get(0, 1).unwrap(), &BitCell::Zero);
        grid.set(0, 1, BitCell::One).unwrap();
        assert_eq!(grid.get(0, 1).unwrap(), &BitCell::One);
        assert!(matches!(grid.get(2, 0), Err(Error::OutOfBounds { .. })));
        assert!(matches!(
            grid.set(0, 2, BitCell::One),
            Err(Error::OutOfBounds { row: 0, col: 2, height: 2, width: 2 })
        ));
    }

    #[test]
    fn step_respects_dead_and_wrap_edge_modes() {
        let mut dead_grid = Grid::new(1, 3, EdgeMode::Dead).unwrap();
        dead_grid.set(0, 2, BitCell::One).unwrap();
        let next_dead = dead_grid.step(&ShiftEastRule);
        assert_eq!(next_dead.to_string(), "...");

        let mut wrap_grid = Grid::new(1, 3, EdgeMode::Wrap).unwrap();
        wrap_grid.set(0, 2, BitCell::One).unwrap();
        let next_wrap = wrap_grid.step(&ShiftEastRule);
        assert_eq!(next_wrap.to_string(), "#..");
    }

    #[test]
    fn step_updates_synchronously() {
        let mut grid = Grid::new(1, 3, EdgeMode::Dead).unwrap();
        grid.set(0, 0, BitCell::One).unwrap();
        let next = grid.step(&ShiftEastRule);
        assert_eq!(next.to_string(), ".#.");
    }

    #[test]
    fn display_prints_one_line_per_row() {
        let mut grid = Grid::new(2, 3, EdgeMode::Dead).unwrap();
        grid.set(0, 1, BitCell::One).unwrap();
        grid.set(1, 2, BitCell::One).unwrap();
        assert_eq!(grid.to_string(), ".#.\n..#");
        assert_eq!(grid.display_colored(), ".#.\n..#");
    }

    #[test]
    fn random_grid_respects_dimensions_and_rejects_zero() {
        let grid = Grid::<BitCell>::random(3, 4, EdgeMode::Wrap).unwrap();
        assert_eq!(grid.height(), 3);
        assert_eq!(grid.width(), 4);
        assert_eq!(grid.edge_mode(), EdgeMode::Wrap);
        assert!(matches!(
            Grid::<BitCell>::random(0, 4, EdgeMode::Dead),
            Err(Error::InvalidDimensions { .. })
        ));
    }
}
