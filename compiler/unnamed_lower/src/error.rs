use ariadne::{Label, ReportKind};
use unnamed_common::{AsReport, Report, Span, StrIdx, interner};

#[derive(Debug, Clone)]
pub struct NameDefinedMultipleTimes {
    pub name: StrIdx,

    pub first_occurrence: Span,
    pub second_occurrence: Span,
}

impl AsReport for NameDefinedMultipleTimes {
    fn as_report(&self) -> Report {
        let name = interner::DEFAULT.get(self.name);
        let mut report = Report::build(ReportKind::Error, self.second_occurrence)
            .with_message(format_args!("name {name} defined multiple times"));

        report.add_label(Label::new(self.first_occurrence).with_message("first defined here"));
        report.add_label(Label::new(self.second_occurrence).with_message("then defined here"));

        report.finish()
    }
}
