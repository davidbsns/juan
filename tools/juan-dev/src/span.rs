use crate::error::DevError;
use juan_diagnostics::render::{Diagnostic, Severity, render};
use juan_span::Span;

pub fn run(file: &str, input: &str, start: &str, length: &str) -> Result<(), DevError> {
    let start = start.parse::<u32>().map_err(|_| DevError::InvalidSpan)?;
    let length = length.parse::<u32>().map_err(|_| DevError::InvalidSpan)?;
    let end = start.checked_add(length).ok_or(DevError::InvalidSpan)?;
    let span = Span::new(start as usize, end as usize);
    let text = input.get(span.range()).ok_or(DevError::InvalidSpan)?;
    let mut diagnostic =
        Diagnostic::error(span, format!("Bytes {start}..{end}")).label(span, &format!("{text:?}"));
    diagnostic.severity = Severity::Advice;
    render(&diagnostic, file, input);
    Ok(())
}
