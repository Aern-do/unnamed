use crate::error;
use cranelift_entity::EntityRef;
use unnamed_ast::Ident;
use unnamed_common::{AsReport, Report, Span, StrIdx, Symbol, SymbolMap};

pub fn ensure_not_exists<K: EntityRef>(
    symbol_map: &SymbolMap<K>,
    symbol: StrIdx,
    occurrence_span: Span,
) -> Result<(), Report> {
    if let Some((_, data)) = symbol_map.get(&symbol) {
        let error = error::NameDefinedMultipleTimes {
            name: data.value,
            first_occurrence: data.span,
            second_occurrence: occurrence_span,
        };

        return Err(error.as_report());
    }

    Ok(())
}

pub fn symbol_from_ident(value: Ident) -> Symbol {
    Symbol::new(value.ident, value.span)
}
