/// ANSI escape sequence that resets terminal text styling.
// pub const ANSI_RESET: &str = "\x1b[0m";

pub trait Cell: Clone + PartialEq + Default {

    fn to_char(&self) -> char;

    fn from_char(ch: char) -> Option<Self>;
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
}
