//! Source locations and diagnostics for the qel engine.

/// A half-open byte range in the qel program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub(crate) fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    pub(crate) fn join(self, other: Span) -> Self {
        Self {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}

/// Which user-facing diagnostic family an error belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ErrorKind {
    Parse,
    Runtime,
    Input,
}

/// A qel diagnostic. `message` is the engine detail; the command layer
/// localizes the family label and appends this detail.
#[derive(Debug, Clone)]
pub(crate) struct QelError {
    pub kind: ErrorKind,
    pub message: String,
    pub span: Option<Span>,
}

impl QelError {
    pub(crate) fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            span: None,
        }
    }

    pub(crate) fn at(kind: ErrorKind, span: Span, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            span: Some(span),
        }
    }

    pub(crate) fn parse(span: Span, message: impl Into<String>) -> Self {
        Self::at(ErrorKind::Parse, span, message)
    }

    pub(crate) fn runtime(span: Span, message: impl Into<String>) -> Self {
        Self::at(ErrorKind::Runtime, span, message)
    }

    pub(crate) fn input(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Input, message)
    }
}

/// 1-based `(line, column)` for a byte offset. Columns count characters.
pub(crate) fn line_col(source: &str, offset: usize) -> (usize, usize) {
    let offset = offset.min(source.len());
    let before = &source[..offset];
    let line = before.bytes().filter(|b| *b == b'\n').count() + 1;
    let line_start = before.rfind('\n').map(|i| i + 1).unwrap_or(0);
    let column = source[line_start..offset].chars().count() + 1;
    (line, column)
}

/// Render an engine error for a terminal, with a source snippet when a span
/// is available.
pub(crate) fn render_error(source: &str, error: &QelError) -> String {
    let Some(span) = error.span else {
        return error.message.clone();
    };
    let (line, column) = line_col(source, span.start);
    let text = source.lines().nth(line - 1).unwrap_or("");
    let caret = format!("{}^", " ".repeat(column.saturating_sub(1)));
    format!(
        "{} at line {}, column {}:\n  {}\n  {}",
        error.message, line, column, text, caret
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_and_column_are_one_based() {
        let src = "BEGIN {\n  print 1\n}";
        assert_eq!(line_col(src, 0), (1, 1));
        assert_eq!(line_col(src, 10), (2, 3));
        assert_eq!(line_col(src, src.len()), (3, 2));
    }

    #[test]
    fn render_points_at_the_span() {
        let src = "BEGIN { print }";
        let err = QelError::parse(Span::new(14, 15), "missing expression");
        let rendered = render_error(src, &err);
        assert!(rendered.contains("line 1, column 15"));
        assert!(rendered.contains('^'));
    }
}
