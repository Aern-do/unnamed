use std::fmt::{self, Display};

use ariadne::{Label, ReportKind};
use smallvec::SmallVec;
use unnamed_common::{IntoReport, Report, Source, Span};
use unnamed_lexer::TokenKind;

#[derive(Debug, Clone)]
pub struct Error {
    span: Span,
    kind: ErrorKind,
}

impl Error {
    pub fn new(span: Span, kind: ErrorKind) -> Self {
        Self { span, kind }
    }

    pub fn dummy(kind: ErrorKind) -> Self {
        Self {
            span: Span::DUMMY,
            kind,
        }
    }

    pub fn unexpected_eof() -> Self {
        Self::new(Span::DUMMY, ErrorKind::UnexpectedEof)
    }

    pub fn unexpected_token(
        span: Span,
        expected: SmallVec<TokenKind, 4>,
        received: Option<TokenKind>,
    ) -> Self {
        Self::new(span, ErrorKind::UnexpectedToken { expected, received })
    }
}

#[derive(Debug, Clone)]
pub enum ErrorKind {
    UnexpectedEof,
    InvalidAssignment,
    InvalidCallTarget,
    InvalidStructInitTarget,
    UnclosedDelemiter {
        open_delimiter: TokenKind,
        close_delimiter: TokenKind,
    },
    UnexpectedToken {
        expected: SmallVec<TokenKind, 4>,
        received: Option<TokenKind>,
    },
}

struct UnexpectedTokenDisplay {
    expected: SmallVec<TokenKind, 4>,
    received: Option<TokenKind>,
}

impl Display for UnexpectedTokenDisplay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "expected ")?;
        match self.expected.as_ref() {
            [] => panic!("array shouldn't be empty"),
            [expected_kind] => write!(f, "{expected_kind}")?,
            [expected_kinds @ .., last_expected_kind] => {
                for (index, expected_kind) in expected_kinds.iter().enumerate() {
                    write!(f, "{expected_kind}")?;
                    if index != expected_kinds.len() - 1 {
                        write!(f, ", ")?;
                    }
                }
                write!(f, " or {last_expected_kind}")?;
            }
        }

        write!(f, ", received ")?;
        match self.received {
            Some(received_kind) => write!(f, "{received_kind}"),
            None => write!(f, "EOF"),
        }
    }
}

impl IntoReport for Error {
    fn into_report<'s>(self, source: Source<'s>) -> Report<'s> {
        let mut report = Report::build(ReportKind::Error, source.get_span(self.span));

        let message = match self.kind {
            ErrorKind::UnexpectedEof => "unexpected eof",
            ErrorKind::UnexpectedToken { .. } => "unexpected token",
            ErrorKind::InvalidAssignment { .. } => "invalid assignment",
            ErrorKind::UnclosedDelemiter { .. } => "unclosed delimiter",
            ErrorKind::InvalidCallTarget => "invalid call target",
            ErrorKind::InvalidStructInitTarget => "invalid struct init target",
        };
        report.set_message(message);

        match self.kind {
            ErrorKind::UnexpectedToken { expected, received } => {
                let display = UnexpectedTokenDisplay { expected, received };
                let label = Label::new(source.get_span(self.span)).with_message(display);

                report.add_label(label)
            }
            ErrorKind::InvalidAssignment => {
                let label = Label::new(source.get_span(self.span))
                    .with_message("left side of assignment must be an identifier");
                report.add_label(label);
            }

            ErrorKind::UnclosedDelemiter {
                open_delimiter,
                close_delimiter,
            } => {
                let label = Label::new(source.get_span(self.span)).with_message(format_args!(
                    "delimiter {open_delimiter} is not closed, expected {close_delimiter} to close delimiters",
                ));
                report.add_label(label);
            }
            _ => {}
        };

        report.finish()
    }
}
