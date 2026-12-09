use crate::cell::{Cell, Rule};
use crate::grid::Grid;

#[derive(Debug, Clone)]
pub struct Simulation<C: Cell, R: Rule<C>> {
    grid: Grid<C>,
    rule: R,
    generation: usize,
}

impl<C: Cell, R: Rule<C>> Simulation<C, R> {
    pub fn new(grid: Grid<C>, rule: R) -> Self {
        Self {
            grid,
            rule,
            generation: 0,
        }
    }

    pub fn step(&mut self) {
        self.grid = self.grid.step(&self.rule);
        self.generation += 1;
    }

    pub fn grid(&self) -> &Grid<C> {
        &self.grid
    }

    pub fn rule(&self) -> &R {
        &self.rule
    }

    pub fn generation(&self) -> usize {
        self.generation
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::Neighbourhood;
    use crate::grid::EdgeMode;

    #[derive(Debug, Clone, PartialEq, Default)]
    enum ToggleCell {
        #[default]
        Off,
        On,
    }

    impl Cell for ToggleCell {
        fn to_char(&self) -> char {
            match self {
                ToggleCell::Off => '.',
                ToggleCell::On => '#',
            }
        }

        fn from_char(ch: char) -> Option<Self> {
            match ch {
                '.' => Some(ToggleCell::Off),
                '#' => Some(ToggleCell::On),
                _ => None,
            }
        }

        fn random<R: rand::Rng>(rng: &mut R) -> Self {
            if rng.random_bool(0.5) {
                ToggleCell::On
            } else {
                ToggleCell::Off
            }
        }
    }

    struct FlipRule;

    impl Rule<ToggleCell> for FlipRule {
        fn neighbourhood(&self) -> Neighbourhood {
            Neighbourhood::VonNeumann
        }

        fn next_state(&self, current: &ToggleCell, _neighbours: &[ToggleCell]) -> ToggleCell {
            match current {
                ToggleCell::Off => ToggleCell::On,
                ToggleCell::On => ToggleCell::Off,
            }
        }
    }

    #[test]
    fn starts_at_generation_zero_and_advances() {
        let grid = Grid::<ToggleCell>::new(2, 2, EdgeMode::Dead).unwrap();
        let mut sim = Simulation::new(grid, FlipRule);

        assert_eq!(sim.generation(), 0);
        assert_eq!(sim.grid().to_string(), "..\n..");
        assert_eq!(sim.rule().neighbourhood(), Neighbourhood::VonNeumann);

        sim.step();
        assert_eq!(sim.generation(), 1);
        assert_eq!(sim.grid().to_string(), "##\n##");

        sim.step();
        assert_eq!(sim.generation(), 2);
        assert_eq!(sim.grid().to_string(), "..\n..");
    }
}
