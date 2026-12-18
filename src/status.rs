use std::fmt::Display;

use clap::ValueEnum;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Pending,
    InProgress,
    Done,
}

impl Status {
    #[allow(unused)]
    pub fn is_pending(&self) -> bool {
        matches!(self, Status::Pending)
    }

    #[allow(unused)]
    pub fn is_in_progress(&self) -> bool {
        matches!(self, Status::InProgress)
    }

    #[allow(unused)]
    pub fn is_done(&self) -> bool {
        matches!(self, Status::Done)
    }
}

impl Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Status::Pending => write!(f, "Pending"),
            Status::InProgress => write!(f, "In Progress"),
            Status::Done => write!(f, "Done"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;

    #[rstest]
    fn display_matches_expected() {
        assert_eq!(Status::Pending.to_string(), "Pending");
        assert_eq!(Status::InProgress.to_string(), "In Progress");
        assert_eq!(Status::Done.to_string(), "Done");
    }
}
