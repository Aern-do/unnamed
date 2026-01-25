use std::fmt::{Display, Formatter, Result};

#[derive(Debug, Clone)]
pub struct Repeat<D> {
    value: D,
    amount: usize,
}

impl<D> Repeat<D> {
    pub fn new(value: D, amount: usize) -> Self {
        Self { value, amount }
    }
}

impl<D: Display> Display for Repeat<D> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        for _ in 0..self.amount {
            write!(f, "{}", self.value)?;
        }

        Ok(())
    }
}
