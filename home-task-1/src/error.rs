use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("coordinates ({row}, {col}) are out of bounds for grid {height}x{width}")]
    OutOfBounds {
        row: usize,
        col: usize,
        height: usize,
        width: usize,
    },

    #[error("invalid grid dimensions {height}x{width}: both must be greater than zero")]
    InvalidDimensions { height: usize, width: usize },

    #[error("unknown symbol '{symbol}' at line {line}, column {col}")]
    UnknownSymbol {
        symbol: char,
        line: usize,
        col: usize,
    },

    #[error("uneven row length at line {line}: expected {expected}, found {found}")]
    UnevenRows {
        expected: usize,
        found: usize,
        line: usize,
    },

    #[error("pattern is empty")]
    EmptyPattern,

    #[error(
        "pattern ({pattern_h}x{pattern_w}) does not fit at ({offset_row}, {offset_col}) in grid ({grid_h}x{grid_w})"
    )]
    PatternDoesNotFit {
        pattern_h: usize,
        pattern_w: usize,
        offset_row: usize,
        offset_col: usize,
        grid_h: usize,
        grid_w: usize,
    },

    #[error("invalid rule string '{0}': expected B<digits>/S<digits> (digits 0-8)")]
    InvalidRuleString(String),

    #[error("unknown rule '{0}'")]
    UnknownRule(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_grid_and_io_errors() {
        let oob = Error::OutOfBounds {
            row: 3,
            col: 5,
            height: 3,
            width: 4,
        };
        assert!(oob.to_string().contains("(3, 5)"));

        let dim = Error::InvalidDimensions {
            height: 0,
            width: 5,
        };
        assert!(dim.to_string().contains("0x5"));

        let io_err = Error::from(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "missing",
        ));
        assert!(io_err.to_string().contains("missing"));

        let rule_err = Error::UnknownRule("foo".to_string());
        assert!(rule_err.to_string().contains("foo"));

        let bad_spec = Error::InvalidRuleString("B9/S23".to_string());
        assert!(bad_spec.to_string().contains("B9/S23"));
    }

    #[test]
    fn formats_pattern_errors() {
        let sym = Error::UnknownSymbol {
            symbol: '?',
            line: 2,
            col: 4,
        };
        assert!(sym.to_string().contains("line 2, column 4"));

        let uneven = Error::UnevenRows {
            expected: 3,
            found: 2,
            line: 2,
        };
        assert!(uneven.to_string().contains("line 2"));

        assert!(Error::EmptyPattern.to_string().contains("empty"));

        let no_fit = Error::PatternDoesNotFit {
            pattern_h: 5,
            pattern_w: 5,
            offset_row: 1,
            offset_col: 1,
            grid_h: 4,
            grid_w: 4,
        };
        assert!(no_fit.to_string().contains("5x5"));
    }
}
