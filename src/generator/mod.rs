use std::collections::BTreeMap;
use std::fmt::Write;

/// Emits the content of the Component in ical-format.
///
pub trait Emitter {
    /// creates a textual-representation of this object and all it's properties
    /// in ical-format.
    fn generate<W: Write>(&self, w: &mut W) -> std::fmt::Result;

    fn generate_string(&self) -> String {
        let mut out = String::new();
        self.generate(&mut out)
            .expect("Formatting to a string is infallible");
        out
    }
}

impl<K, T: Emitter> Emitter for BTreeMap<K, T> {
    fn generate<W: Write>(&self, w: &mut W) -> std::fmt::Result {
        for component in self.values() {
            component.generate(w)?;
        }
        Ok(())
    }
}

impl<T: Emitter> Emitter for Option<T> {
    fn generate<W: Write>(&self, w: &mut W) -> std::fmt::Result {
        if let Some(val) = self {
            val.generate(w)?;
        }
        Ok(())
    }
}

impl<T: Emitter> Emitter for Vec<T> {
    fn generate<W: Write>(&self, w: &mut W) -> std::fmt::Result {
        for component in self {
            component.generate(w)?;
        }
        Ok(())
    }
}

/// Content lines are folded after this many octets, without the line break (RFC 5545
/// section 3.1, RFC 6350 section 3.2)
const MAX_LINE_LEN: usize = 75;

pub struct LineWriter<'w, W: Write> {
    writer: &'w mut W,
    /// Octets in the current line
    current_line_len: usize,
}

impl<'w, W: Write> LineWriter<'w, W> {
    pub const fn new(writer: &'w mut W) -> Self {
        Self {
            writer,
            current_line_len: 0,
        }
    }

    fn break_line(&mut self) -> std::fmt::Result {
        self.writer.write_str("\r\n ")?;
        self.current_line_len = 1;
        Ok(())
    }

    fn write_folded(&mut self, mut rest: &str) -> std::fmt::Result {
        while !rest.is_empty() {
            let remaining_capacity = MAX_LINE_LEN - self.current_line_len;
            // The longest start of `rest` that fits, without splitting a multi-octet character
            let byte_idx = rest
                .char_indices()
                .map(|(i_byte, chr)| i_byte + chr.len_utf8())
                .take_while(|&end| end <= remaining_capacity)
                .last()
                .unwrap_or(0);
            if byte_idx == 0 {
                self.break_line()?;
                continue;
            }

            let to_write;
            (to_write, rest) = rest.split_at(byte_idx);

            self.writer.write_str(to_write)?;
            self.current_line_len += byte_idx;
        }
        Ok(())
    }
}

impl<'w, W: Write> Write for LineWriter<'w, W> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        // A line break ends the line: it is neither folded nor counted
        let mut lines = s.split("\r\n");
        if let Some(first) = lines.next() {
            self.write_folded(first)?;
        }
        for line in lines {
            self.writer.write_str("\r\n")?;
            self.current_line_len = 0;
            self.write_folded(line)?;
        }
        Ok(())
    }

    fn write_char(&mut self, c: char) -> std::fmt::Result {
        if self.current_line_len + c.len_utf8() > MAX_LINE_LEN {
            self.break_line()?;
        }
        self.writer.write_char(c)?;
        self.current_line_len += c.len_utf8();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Write;

    use super::LineWriter;

    fn split_line(text: &str) -> String {
        let mut out = String::new();
        let mut writer = LineWriter::new(&mut out);
        writer.write_str(text).unwrap();
        out
    }

    #[rstest::rstest]
    #[case("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa75")]
    #[case("a")]
    #[case("sönderzaichän :))❗okay woow❗")]
    fn split_line_unchanged(#[case] input: &str) {
        let mut out = String::new();
        let mut writer = LineWriter::new(&mut out);
        writer.write_str(input).unwrap();
        assert_eq!(input, out);
    }

    #[test]
    fn split_long_line() {
        let text = "The ability to return a type that is only specified by the trait it impleme\r\n \
                     n\r\n";
        assert_eq!(text, split_line(&text.replace("\r\n ", "")));
        let text = "The ability to return a type that is only specified by the trait it impleme\r\n \
                     nts is especially useful in the context closures and iterators, which we c\r\n \
                     over in Chapter 13. Closures and iterators create types that only the comp\r\n \
                     iler knows or types that are very long to specify.\r\n";
        assert_eq!(text, split_line(&text.replace("\r\n ", "")));
    }

    /// Folded lines are at most 75 octets long and unfold to the input
    fn assert_folded(input: &str, out: &str) {
        assert_eq!(input, out.replace("\r\n ", ""));
        for line in out.split("\r\n") {
            assert!(line.len() <= 75, "{} octets: {line:?}", line.len());
        }
    }

    #[test]
    fn split_long_line_multibyte() {
        // the following text includes multibyte characters (UTF-8) at strategic places to ensure
        // split_line would panic if not multibyte aware
        let text = "DESCRIPTION:ABCDEFGHIJ\\n\\nKLMNOPQRSTUVWXYZ123456789üABCDEFGHIJKLMNOPQRS\\n\\n\
                    TUVWXYZ123456ä7890ABCDEFGHIJKLM\\n\\nNOPQRSTUVWXYZ1234567890ABCDEFGHIJKLMNOP\
                    QRSTUVWXöYZ1234567890ABCDEFGHIJKLMNOPQRSTUVWX\\n\\nYZ1234567890abcdefghiÜjkl\
                    m\\nnopqrstuvwx";
        assert_folded(text, &split_line(text));
    }

    #[test]
    fn split_line_counts_octets() {
        // 40 characters, 80 octets: 37 fit into the first line (74 octets), the 38th would not
        let text = "ä".repeat(40);
        assert_eq!(
            format!("{}\r\n {}", "ä".repeat(37), "ä".repeat(3)),
            split_line(&text)
        );

        for text in [
            "❗".repeat(100),
            format!("SUMMARY:{}", "€".repeat(60)),
            format!("{}😀{}", "a".repeat(73), "b".repeat(80)),
            format!("{}ü", "a".repeat(74)),
        ] {
            assert_folded(&text, &split_line(&text));
        }
    }

    #[test]
    fn write_char_counts_octets() {
        let mut out = String::new();
        let mut writer = LineWriter::new(&mut out);
        writer.write_str(&"a".repeat(73)).unwrap();
        writer.write_char('ü').unwrap();
        writer.write_char('ü').unwrap();
        assert_eq!(format!("{}ü\r\n ü", "a".repeat(73)), out);
    }

    #[test]
    fn line_break_is_not_folded() {
        for len in [73, 74, 75, 76, 149, 150] {
            let text = format!("{}\r\n", "a".repeat(len));
            let out = split_line(&text);
            assert!(out.ends_with("a\r\n"), "{len}: {out:?}");
            assert_folded(&text, &out);
        }
        assert_eq!(
            format!("{}\r\n{}", "a".repeat(74), "b".repeat(75)),
            split_line(&format!("{}\r\n{}", "a".repeat(74), "b".repeat(75)))
        );
    }
}
