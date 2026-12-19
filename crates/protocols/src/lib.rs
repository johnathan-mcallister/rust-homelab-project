//! Protocol identifiers used by discovery and topology components.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protocol {
    Http,
    Https,
    Ssh,
    Dns,
}

impl Protocol {
    pub const fn default_port(self) -> u16 {
        match self {
            Self::Http => 80,
            Self::Https => 443,
            Self::Ssh => 22,
            Self::Dns => 53,
        }
    }
}
