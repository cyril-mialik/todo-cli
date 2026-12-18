use std::fmt::Display;

use clap::ValueEnum;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
    #[allow(unused)]
    pub fn is_low(&self) -> bool {
        matches!(self, Priority::Low)
    }

    #[allow(unused)]
    pub fn is_medium(&self) -> bool {
        matches!(self, Priority::Medium)
    }

    #[allow(unused)]
    pub fn is_high(&self) -> bool {
        matches!(self, Priority::High)
    }
}

impl Display for Priority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Priority::Low => write!(f, "Low"),
            Priority::Medium => write!(f, "Medium"),
            Priority::High => write!(f, "High"),
        }
    }
}
