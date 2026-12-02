use laravel::prelude::*;
use serde::Serialize;

const WORDS_PER_MINUTE: usize = 200;

/// A trait is Rust's interface: implementors supply the text and inherit the default methods.
pub trait Summarize {
    fn text(&self) -> &str;

    fn excerpt(&self, length: usize) -> String {
        self.text().limit(length)
    }

    fn word_count(&self) -> usize {
        self.text().split_whitespace().count()
    }

    fn reading_minutes(&self) -> usize {
        self.word_count().div_ceil(WORDS_PER_MINUTE).max(1)
    }
}

/// A struct with an `impl` block is the closest thing Rust has to a class.
#[derive(Debug, PartialEq, Serialize)]
pub struct Summary {
    pub excerpt: String,
    pub word_count: usize,
    pub reading_minutes: usize,
}

impl Summary {
    pub fn of(item: &impl Summarize) -> Self {
        Self {
            excerpt: item.excerpt(150),
            word_count: item.word_count(),
            reading_minutes: item.reading_minutes(),
        }
    }
}
