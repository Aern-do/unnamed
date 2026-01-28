pub mod metadata;
pub mod symbol_map;
pub use metadata::*;

#[macro_export]
macro_rules! define_idxs {
    ($($vis:vis struct $name:ident);* $(;)?) => {
        $(
            #[derive(Debug, Clone, Copy, PartialEq, Eq)]
            $vis struct $name(u32);
            cranelift_entity::entity_impl!($name);
        )*
    };
}
