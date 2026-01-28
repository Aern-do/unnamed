use crate::Span;

pub type Report = ariadne::Report<'static, Span>;
pub type Label = ariadne::Label<Span>;

pub trait AsReport {
    fn as_report(&self) -> Report;
}
