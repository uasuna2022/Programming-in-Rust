use std::path::PathBuf;

use clap::{Parser, ValueEnum};
use home_task_1::grid::EdgeMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum EdgeArg {
    Dead,
    Wrap,
}

impl EdgeArg {
    pub fn to_edge_mode(self) -> EdgeMode {
        match self {
            EdgeArg::Dead => EdgeMode::Dead,
            EdgeArg::Wrap => EdgeMode::Wrap,
        }
    }
}

#[derive(Debug, Parser)]
#[command(name = "home-task-1", about = "Cellular automata simulator")]
pub struct Cli {
    #[arg(short = 'r', long = "rule", default_value = "life")]
    pub rule: String,

    #[arg(short = 'f', long = "pattern")]
    pub pattern: Option<PathBuf>,

    #[arg(short = 'w', long = "width", default_value_t = 40)]
    pub width: usize,

    #[arg(short = 'H', long = "height", default_value_t = 20)]
    pub height: usize,

    #[arg(short = 'e', long = "edge", value_enum, default_value_t = EdgeArg::Dead)]
    pub edge: EdgeArg,

    #[arg(short = 'n', long = "steps", default_value_t = 100)]
    pub steps: usize,

    #[arg(short = 't', long = "delay", default_value_t = 100)]
    pub delay: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_defaults_and_custom_flags() {
        let defaults = Cli::try_parse_from(["app"]).unwrap();
        assert_eq!(defaults.rule, "life");
        assert_eq!(defaults.width, 40);
        assert_eq!(defaults.height, 20);
        assert_eq!(defaults.edge.to_edge_mode(), EdgeMode::Dead);
        assert_eq!(defaults.steps, 100);
        assert_eq!(defaults.delay, 100);
        assert!(defaults.pattern.is_none());

        let custom = Cli::try_parse_from([
            "app",
            "-r",
            "ant",
            "-f",
            "patterns/ant_single.txt",
            "-w",
            "30",
            "-H",
            "15",
            "-e",
            "wrap",
            "-n",
            "50",
            "-t",
            "25",
        ])
        .unwrap();
        assert_eq!(custom.rule, "ant");
        assert_eq!(custom.width, 30);
        assert_eq!(custom.height, 15);
        assert_eq!(custom.edge.to_edge_mode(), EdgeMode::Wrap);
        assert_eq!(custom.steps, 50);
        assert_eq!(custom.delay, 25);
        assert_eq!(custom.pattern, Some(PathBuf::from("patterns/ant_single.txt")));
    }

    #[test]
    fn rejects_invalid_edge_mode() {
        let res = Cli::try_parse_from(["app", "-e", "invalid"]);
        assert!(res.is_err());
    }
}
