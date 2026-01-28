use ariadne::ReportKind;
use unnamed_common::{AsReport, Label, Report, Span, StrIdx, interner};

#[derive(Debug, Clone, Copy)]
pub struct UnknownName {
    pub name: StrIdx,
    pub span: Span,
}

impl AsReport for UnknownName {
    fn as_report(&self) -> Report {
        let mut report = Report::build(ReportKind::Error, self.span).with_message("unknown name");

        let name = interner::DEFAULT.get(self.name);
        let label = Label::new(self.span).with_message(format_args!("unknown name {name}"));
        report.add_label(label);

        report.finish()
    }
}
