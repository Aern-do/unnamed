pub mod ty;

use std::fmt::Display;

use cranelift_entity::EntityRef;
use unnamed_common::{EntityListIterExt, Symbol, interner};
use unnamed_ir::{Ir, IrDb};

use crate::Node;

pub trait Dump {
    fn dump(&self, ctx: &IrDb) -> Node;
}

fn ir_node<N: Display, I: EntityRef>(name: N, idx: I, symbol: Symbol) -> Node {
    let ident = interner::DEFAULT.get(symbol.value);

    Node::new(
        format_args!("{name}({idx} => {ident})", idx = idx.index()),
        symbol.span,
    )
}

impl Dump for Ir {
    fn dump(&self, db: &IrDb) -> Node {
        let mut node = Node::new_empty("Ir");

        for ty in self.tys.iter(&db.tys.pool) {
            node = node.children(ty.dump(db))
        }

        node
    }
}
