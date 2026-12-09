use std::fs;
use std::path::Path;

use crate::cell::Cell;
use crate::error::{Error, Result};
use crate::grid::{EdgeMode, Grid};

pub fn parse_pattern<C: Cell>(input: &str, edge_mode: EdgeMode) -> Result<Grid<C>> {
    let lines: Vec<&str> = input.lines().collect();
    if lines.is_empty() {
        return Err(Error::EmptyPattern);
    }
    let width = lines[0].chars().count();
    if width == 0 {
        return Err(Error::EmptyPattern);
    }
    let mut grid = Grid::new(lines.len(), width, edge_mode)?;
    for (row_idx, line) in lines.iter().enumerate() {
        let row_len = line.chars().count();
        if row_len != width {
            return Err(Error::UnevenRows {
                expected: width,
                found: row_len,
                line: row_idx + 1,
            });
        }
        parse_row(&mut grid, row_idx, line)?;
    }
    Ok(grid)
}

fn parse_row<C: Cell>(grid: &mut Grid<C>, row_idx: usize, line: &str) -> Result<()> {
    for (col_idx, ch) in line.chars().enumerate() {
        match C::from_char(ch) {
            Some(cell) => grid.set(row_idx, col_idx, cell)?,
            None => {
                return Err(Error::UnknownSymbol {
                    symbol: ch,
                    line: row_idx + 1,
                    col: col_idx + 1,
                });
            }
        }
    }
    Ok(())
}

pub fn load_pattern_file<C: Cell>(path: &Path, edge_mode: EdgeMode) -> Result<Grid<C>> {
    let content = fs::read_to_string(path)?;
    parse_pattern(&content, edge_mode)
}

pub fn paste<C: Cell>(target: &mut Grid<C>, pattern: &Grid<C>, 
    offset_row: usize, offset_col: usize) -> Result<()> {
    if offset_row + pattern.height() > target.height()
        || offset_col + pattern.width() > target.width()
    {
        return Err(Error::PatternDoesNotFit {
            pattern_h: pattern.height(),
            pattern_w: pattern.width(),
            offset_row,
            offset_col,
            grid_h: target.height(),
            grid_w: target.width(),
        });
    }
    for r in 0..pattern.height() {
        for c in 0..pattern.width() {
            let cell = pattern.get(r, c)?.clone();
            target.set(offset_row + r, offset_col + c, cell)?;
        }
    }
    Ok(())
}

pub fn paste_centered<C: Cell>(target: &mut Grid<C>, pattern: &Grid<C>) -> Result<()> {
    if pattern.height() > target.height() || pattern.width() > target.width() {
        return Err(Error::PatternDoesNotFit {
            pattern_h: pattern.height(),
            pattern_w: pattern.width(),
            offset_row: 0,
            offset_col: 0,
            grid_h: target.height(),
            grid_w: target.width(),
        });
    }
    let offset_row = (target.height() - pattern.height()) / 2;
    let offset_col = (target.width() - pattern.width()) / 2;
    paste(target, pattern, offset_row, offset_col)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::briain::BriainCell;
    use crate::rules::langtons_ant::AntCell;
    use crate::rules::life::LifeCell;

    #[test]
    fn parses_patterns_for_all_three_automata() {
        let life = parse_pattern::<LifeCell>(".#.\n..#\n###", EdgeMode::Dead).unwrap();
        assert_eq!(life.height(), 3);
        assert_eq!(life.width(), 3);
        assert_eq!(life.to_string(), ".#.\n..#\n###");

        let brain = parse_pattern::<BriainCell>(".#o\no#.", EdgeMode::Wrap).unwrap();
        assert_eq!(brain.to_string(), ".#o\no#.");

        let ant = parse_pattern::<AntCell>("^>v<\n.#NE", EdgeMode::Dead).unwrap();
        assert_eq!(ant.to_string(), "^>v<\n.#NE");
    }

    #[test]
    fn loads_starter_pattern_files() {
        let glider =
            load_pattern_file::<LifeCell>(Path::new("patterns/life_glider.txt"), EdgeMode::Dead)
                .unwrap();
        assert_eq!(glider.to_string(), ".#.\n..#\n###");

        let ant =
            load_pattern_file::<AntCell>(Path::new("patterns/ant_single.txt"), EdgeMode::Dead)
                .unwrap();
        assert_eq!(ant.to_string(), "^");

        let missing =
            load_pattern_file::<LifeCell>(Path::new("patterns/does_not_exist.txt"), EdgeMode::Dead);
        assert!(matches!(missing, Err(Error::Io(_))));
    }

    #[test]
    fn rejects_empty_uneven_and_unknown_symbol_patterns() {
        assert!(matches!(
            parse_pattern::<LifeCell>("", EdgeMode::Dead),
            Err(Error::EmptyPattern)
        ));
        assert!(matches!(
            parse_pattern::<LifeCell>("...\n..", EdgeMode::Dead),
            Err(Error::UnevenRows {
                expected: 3,
                found: 2,
                line: 2
            })
        ));
        assert!(matches!(
            parse_pattern::<LifeCell>("...\n.?.", EdgeMode::Dead),
            Err(Error::UnknownSymbol {
                symbol: '?',
                line: 2,
                col: 2
            })
        ));
    }

    #[test]
    fn pastes_at_offset_and_centered_and_rejects_overflow() {
        let pattern = parse_pattern::<LifeCell>("##\n##", EdgeMode::Dead).unwrap();
        let mut target = Grid::<LifeCell>::new(4, 4, EdgeMode::Dead).unwrap();

        paste_centered(&mut target, &pattern).unwrap();
        assert_eq!(target.to_string(), "....\n.##.\n.##.\n....");

        assert!(matches!(
            paste(&mut target, &pattern, 3, 3),
            Err(Error::PatternDoesNotFit { .. })
        ));

        let mut tiny = Grid::<LifeCell>::new(1, 1, EdgeMode::Dead).unwrap();
        assert!(matches!(
            paste_centered(&mut tiny, &pattern),
            Err(Error::PatternDoesNotFit { .. })
        ));
    }
}
