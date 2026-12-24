//! Turns source text into words, literals and punctuation.

use crate::fail_at;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Word,
    Number,
    Text,
    Mark,
    End,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub kind: Kind,
    pub text: Vec<u8>,
    pub file: String,
    pub line: usize,
    pub col: usize,
    /// Is this the first token on its line?
    pub first: bool,
}

impl Token {
    pub fn is(&self, word: &str) -> bool {
        self.kind == Kind::Word && self.text == word.as_bytes()
    }
    pub fn is_mark(&self, mark: &str) -> bool {
        self.kind == Kind::Mark && self.text == mark.as_bytes()
    }
    pub fn string(&self) -> String {
        String::from_utf8_lossy(&self.text).into_owned()
    }
    pub fn show(&self) -> String {
        match self.kind {
            Kind::End => "the end of the file".into(),
            Kind::Text => "a text literal".into(),
            _ => format!("'{}'", self.string()),
        }
    }
}

fn is_letter(c: u8) -> bool {
    c.is_ascii_alphabetic()
}

fn symbol_hint(c: u8) -> &'static str {
    match c {
        b'+' => "write 'plus' for numbers, or 'followed by' to join text",
        b'-' => "write 'minus'",
        b'*' => "write 'times'",
        b'/' => "write 'divided by'",
        b'%' => "write 'modulo'",
        b'=' => "write 'is' to compare or introduce a name, or 'becomes' to change it",
        b'<' => "write 'is less than' or 'is at most'",
        b'>' => "write 'is greater than' or 'is at least'",
        b'\'' => "text goes in double quotes, and possession is written 'the name of person'",
        b'[' | b'{' => "write 'a new List of Number with 1, 2, 3' for a list, and indent blocks",
        b'\t' => "indent with spaces, not tabs",
        _ => "English++ uses words, numbers, \"text\", and the marks . , : ( )",
    }
}

pub fn lex(file: &str, source: &[u8], out: &mut Vec<Token>) {
    let mut i = 0;
    let mut line = 1;
    let mut line_start = 0;
    let mut first = true;
    let mut sentence_start = true;
    if source.starts_with(b"\xEF\xBB\xBF") {
        i = 3;
        line_start = 3;
    }
    let at = |k: usize| -> u8 { source.get(k).copied().unwrap_or(0) };
    while i < source.len() {
        let c = source[i];
        if c == b'\n' {
            line += 1;
            i += 1;
            line_start = i;
            first = true;
            continue;
        }
        if c == b' ' || c == b'\r' {
            i += 1;
            continue;
        }
        let col = i - line_start + 1;
        let start = i;
        let kind;
        let mut text = Vec::new();
        if is_letter(c) {
            kind = Kind::Word;
            while is_letter(at(i)) || at(i).is_ascii_digit() || at(i) == b'-' || at(i) == b'_' {
                i += 1;
            }
            text.extend_from_slice(&source[start..i]);
            if sentence_start {
                if text == b"Note" && at(i) == b':' {
                    while i < source.len() && source[i] != b'\n' {
                        i += 1;
                    }
                    continue;
                }
                text[0] = text[0].to_ascii_lowercase();
            }
            if text.starts_with(b"raw-") && !out_is_runtime(file) {
                fail_at(file, line, &format!("'{}' is private to the runtime", String::from_utf8_lossy(&text)), "names may not begin with 'raw-'");
            }
        } else if c.is_ascii_digit() || (c == b'-' && at(i + 1).is_ascii_digit()) {
            kind = Kind::Number;
            i += 1;
            while at(i).is_ascii_digit() {
                i += 1;
            }
            if is_letter(at(i)) {
                fail_at(file, line, "a number runs into a word", "put a space between them");
            }
            if at(i) == b'.' && at(i + 1).is_ascii_digit() {
                fail_at(file, line, "a Number must be whole", "scale the value, for example count cents instead of dollars");
            }
            text.extend_from_slice(&source[start..i]);
            if std::str::from_utf8(&text).unwrap().parse::<i64>().is_err() {
                fail_at(file, line, "this number is too large", "a Number has 64 bits, so its limit is 9223372036854775807");
            }
        } else if c == b'"' {
            kind = Kind::Text;
            i += 1;
            while at(i) != b'"' {
                if i >= source.len() || source[i] == b'\n' {
                    fail_at(file, line, "this text has no closing quotation mark", "end it on the same line, and write a line break as \\n");
                }
                let mut b = source[i];
                if b == b'\\' {
                    i += 1;
                    b = match at(i) {
                        b'n' => b'\n',
                        b'r' => b'\r',
                        b't' => b'\t',
                        b'"' => b'"',
                        b'\\' => b'\\',
                        _ => fail_at(file, line, "unknown escape in text", "the escapes are \\n \\r \\t \\\" and \\\\"),
                    };
                }
                text.push(b);
                i += 1;
            }
            i += 1;
        } else if b".,:()".contains(&c) {
            kind = Kind::Mark;
            i += 1;
            text.push(c);
        } else {
            fail_at(file, line, "this symbol is not part of English++", symbol_hint(c));
        }
        sentence_start = kind == Kind::Mark && (c == b'.' || c == b':');
        out.push(Token { kind, text, file: file.into(), line, col, first });
        first = false;
    }
    out.push(Token { kind: Kind::End, text: Vec::new(), file: file.into(), line, col: 0, first: true });
}

fn out_is_runtime(file: &str) -> bool {
    file == crate::RUNTIME_NAME
}
