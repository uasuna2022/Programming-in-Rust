mod cli;

use std::io::{self, Write};
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use clap::Parser;
use cli::Cli;
use cell_automata::cell::{Cell, Rule};
use cell_automata::error::{Error, Result};
use cell_automata::grid::Grid;
use cell_automata::pattern::{load_pattern_file, paste_centered};
use cell_automata::rules::briain::{Briain, BriainCell};
use cell_automata::rules::langtons_ant::{AntCell, LangtonsAnt};
use cell_automata::rules::life::{GameOfLife, LifeCell, LifeLike};
use cell_automata::simulation::Simulation;

fn main() -> ExitCode {
    let args = Cli::parse();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn build_grid<C: Cell>(args: &Cli) -> Result<Grid<C>> {
    let edge = args.edge.to_edge_mode();
    match &args.pattern {
        Some(path) => {
            let mut grid = Grid::new(args.height, args.width, edge)?;
            let pattern = load_pattern_file(path, edge)?;
            paste_centered(&mut grid, &pattern)?;
            Ok(grid)
        }
        None => Grid::random(args.height, args.width, edge),
    }
}

fn animate<C: Cell, R: Rule<C>>(sim: &mut Simulation<C, R>, steps: usize, delay_ms: u64) -> Result<()> {
    for step in 0..=steps {
        print!("\x1b[2J\x1b[H");
        println!("Generation: {}\n{}", sim.generation(), sim.grid().display_colored());
        io::stdout().flush()?;
        if step < steps {
            thread::sleep(Duration::from_millis(delay_ms));
            sim.step();
        }
    }
    Ok(())
}

fn run(args: &Cli) -> Result<()> {
    match args.rule.as_str() {
        "life" => {
            let grid = build_grid::<LifeCell>(args)?;
            let mut sim = Simulation::new(grid, GameOfLife);
            animate(&mut sim, args.steps, args.delay)
        }
        "brain" | "briain" => {
            let grid = build_grid::<BriainCell>(args)?;
            let mut sim = Simulation::new(grid, Briain);
            animate(&mut sim, args.steps, args.delay)
        }
        "ant" => {
            let grid = build_grid::<AntCell>(args)?;
            let mut sim = Simulation::new(grid, LangtonsAnt);
            animate(&mut sim, args.steps, args.delay)
        }
        other if other.contains('/') => {
            let rule = LifeLike::parse(other)?;
            let grid = build_grid::<LifeCell>(args)?;
            let mut sim = Simulation::new(grid, rule);
            animate(&mut sim, args.steps, args.delay)
        }
        other => Err(Error::UnknownRule(other.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unknown_rule_and_invalid_rule_string() {
        let args = Cli::try_parse_from(["app", "-r", "unknown", "-n", "0"]).unwrap();
        assert!(matches!(run(&args), Err(Error::UnknownRule(_))));

        let bad_bs = Cli::try_parse_from(["app", "--rule", "B9/S23", "-n", "0"]).unwrap();
        assert!(matches!(run(&bad_bs), Err(Error::InvalidRuleString(_))));
    }

    #[test]
    fn builds_pattern_and_random_grids() {
        let with_file = Cli::try_parse_from([
            "app",
            "-f",
            "patterns/life_blinker.txt",
            "-w",
            "5",
            "-H",
            "5",
        ])
        .unwrap();
        let grid = build_grid::<LifeCell>(&with_file).unwrap();
        assert_eq!(grid.height(), 5);
        assert_eq!(grid.width(), 5);

        let random_args = Cli::try_parse_from(["app", "-w", "5", "-H", "5"]).unwrap();
        let rand_ant = build_grid::<AntCell>(&random_args).unwrap();
        assert!(matches!(
            rand_ant.get(2, 2).unwrap(),
            AntCell::WithAnt(_, _)
        ));
    }
}
