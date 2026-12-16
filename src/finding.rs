use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Category {
    Punctuation,
    StockPhrase,
    Filler,
    Sycophancy,
    Hedging,
    InvisibleChar,
    Emoji,
    Comment,
    Unfinished,
    Stub,
    Metadata,
    Glow,
    Palette,
}

impl Category {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Punctuation => "punctuation",
            Self::StockPhrase => "stock_phrase",
            Self::Filler => "filler",
            Self::Sycophancy => "sycophancy",
            Self::Hedging => "hedging",
            Self::InvisibleChar => "invisible_char",
            Self::Emoji => "emoji",
            Self::Comment => "comment",
            Self::Unfinished => "unfinished",
            Self::Stub => "stub",
            Self::Metadata => "metadata",
            Self::Glow => "glow",
            Self::Palette => "palette",
        }
    }
}

impl fmt::Display for Category {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub category: Category,
    pub line: usize,
    pub column: usize,
    pub snippet: String,
    pub advice: String,
}

impl Finding {
    #[must_use]
    pub fn new(
        category: Category,
        line: usize,
        column: usize,
        snippet: impl Into<String>,
        advice: impl Into<String>,
    ) -> Self {
        Self {
            category,
            line,
            column,
            snippet: snippet.into(),
            advice: advice.into(),
        }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}:{} {} \"{}\" {}",
            self.line, self.column, self.category, self.snippet, self.advice
        )
    }
}
