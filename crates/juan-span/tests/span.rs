use juan_span::Span;

#[test]
fn ranges_include_the_start_and_exclude_the_end() {
    let src = "let x = 42";
    for (start, end, text) in [(0, 3, "let"), (4, 5, "x"), (8, 10, "42"), (0, 10, src)] {
        let span = Span::new(start, end);
        assert_eq!(span.start(), start);
        assert_eq!(span.end(), end);
        assert_eq!(span.len(), text.len());
        assert_eq!(span.range(), start..end);
        assert_eq!(span.text(src), text);
    }
}

#[test]
fn empty_spans_preserve_the_insertion_point_including_eof() {
    for (src, at) in [("", 0), ("abc", 0), ("abc", 1), ("abc", 3), ("é", 2)] {
        let span = Span::new(at, at);
        assert_eq!(span.len(), 0);
        assert_eq!(span.range(), at..at);
        assert_eq!(span.text(src), "");
    }
}

#[test]
fn reversed_bounds_saturate_to_an_empty_span_at_the_start() {
    let span = Span::new(5, 2);
    assert_eq!(span, Span::new(5, 5));
    assert_eq!(span.text("hello"), "");
}

#[test]
fn unicode_offsets_and_lengths_count_utf8_bytes() {
    let src = "xé€🦀y";
    for (start, end, text) in [(1, 3, "é"), (3, 6, "€"), (6, 10, "🦀"), (10, 11, "y")] {
        let span = Span::new(start, end);
        assert_eq!(span.text(src), text);
        assert_eq!(span.len(), text.len());
    }
}

#[test]
fn multiline_text_preserves_crlf_and_indentation() {
    let src = "{\r\n    42\r\n}";
    assert_eq!(Span::new(1, 11).text(src), "\r\n    42\r\n");
    assert_eq!(Span::new(7, 9).text(src), "42");
}

#[test]
fn empty_span_between_multibyte_characters_is_valid() {
    let span = Span::new(2, 2);
    assert_eq!(span.text("é🦀"), "");
    assert_eq!(span.range(), 2..2);
}

#[test]
fn adjacent_spans_can_split_a_combining_sequence_on_a_scalar_boundary() {
    let src = "e\u{301}";
    assert_eq!(Span::new(0, 1).text(src), "e");
    assert_eq!(Span::new(1, 3).text(src), "\u{301}");
}

#[test]
fn maximum_u32_offsets_and_lengths_are_preserved() {
    let max = u32::MAX as usize;
    for (start, end) in [(0, max), (max - 1, max), (max, max)] {
        let span = Span::new(start, end);
        assert_eq!(span.range(), start..end);
        assert_eq!(span.len(), end - start);
    }
}

#[test]
#[should_panic]
fn text_rejects_a_range_past_eof() {
    Span::new(1, 4).text("abc");
}

#[test]
#[should_panic]
fn text_rejects_a_start_inside_a_utf8_character() {
    Span::new(1, 2).text("é");
}

#[test]
#[should_panic]
fn text_rejects_an_end_inside_a_utf8_character() {
    Span::new(0, 1).text("é");
}
