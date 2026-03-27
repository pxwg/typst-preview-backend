use std::{error::Error, fmt};

#[derive(Debug, Clone)]
pub enum RenderError {
    Typst(String),
    Svg(String),
    Unsupported(String),
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Typst(message) | Self::Svg(message) | Self::Unsupported(message) => {
                f.write_str(message)
            }
        }
    }
}

impl Error for RenderError {}
