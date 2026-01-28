pub mod error;
pub mod passes;
pub use error::*;
pub use passes::*;

use unnamed_common::Report;
use unnamed_ir::IrDb;

pub trait Pass<Input> {
    fn run(&mut self, input: Input, db: &mut IrDb) -> Result<Input, Report>;
}
