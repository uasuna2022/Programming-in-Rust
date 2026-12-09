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

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_error_variants() {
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
    }
}
