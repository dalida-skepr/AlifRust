mod token;
use token::*;
use std::io::Read;

const MAXINDENT: usize = 100;
const MAXLEVEL: usize = 200;

pub struct Lexer {
    src: Vec<u8>,
    pos: usize,          // current byte index
    line_no: i32,
    col: i32,
    indent: usize,
    ind_stack: Vec<i32>,
    alter_ind_stack: Vec<i32>,
    pend_ind: i32,
    level: i32,
    paren_stack: Vec<u8>,
    at_begin_of_line: bool,
    comment_seen: bool,
    comment_start: Option<(i32, i32, usize)>,
    line_had_token: bool,
    ends_with_newline: bool,
    // f-string state
    fstr: Vec<FStrMode>,
}

pub struct FStrMode {
    quote: u8,
    quote_size: i32,
    curly_depth: i32,
    curly_expr_start: i32,
    raw: bool,
    in_format_spec: bool,
    debug: bool,
    in_fstring_mode: bool,
}

pub struct Tok {
    pub ttype: i32,
    pub line: i32,
    pub col: i32,
    pub end_line: i32,
    pub end_col: i32,
    pub start: usize,
    pub end: usize,
}

impl Lexer {
    pub fn new(src: Vec<u8>) -> Self {
        let ends_nl = src.last().map(|b| *b == b'\n').unwrap_or(true);
        Lexer {
            src, pos: 0, line_no: 1, col: 0, indent: 0,
            ind_stack: vec![0], alter_ind_stack: vec![0], pend_ind: 0, level: 0,
            paren_stack: Vec::new(), at_begin_of_line: true, comment_seen: false, comment_start: None, line_had_token: false, ends_with_newline: ends_nl, fstr: Vec::new(),
        }
    }

    fn peek(&self) -> i32 { if self.pos < self.src.len() { self.src[self.pos] as i32 } else { -1 } }

    fn next_char(&mut self) -> i32 {
        if self.pos < self.src.len() {
            let c = self.src[self.pos];
            self.pos += 1;
            self.col += 1;
            if c == b'\n' { self.line_no += 1; self.col = 0; }
            c as i32
        } else { -1 }
    }

    fn next_char_saved(&mut self) -> (i32, (usize, i32, i32)) {
        let st = (self.pos, self.line_no, self.col);
        let c = self.next_char();
        (c, st)
    }

    fn save(&self) -> (usize, i32, i32) { (self.pos, self.line_no, self.col) }

    fn restore(&mut self, st: (usize, i32, i32)) { self.pos = st.0; self.line_no = st.1; self.col = st.2; }

    fn backup(&mut self, c: i32) {
        if c != -1 && self.pos > 0 {
            self.pos -= 1;
            self.col -= 1;
            if c == b'\n' as i32 { self.line_no -= 1; }
        }
    }

    fn make(&self, ttype: i32, start: usize, end: usize, sl: i32, sc: i32, el: i32, ec: i32) -> Tok {
        Tok { ttype, line: sl, col: sc, end_line: el, end_col: ec, start, end }
    }

    fn fstr_frame_text(&self) -> bool {
        match self.fstr.last() { Some(m) => m.in_fstring_mode, None => false }
    }

    fn fstring_get(&mut self) -> Tok {
        let start = self.pos;
        let start_line = self.line_no;
        let start_col = self.col;
        let (quote, qsize, raw) = match self.fstr.last() { Some(m) => (m.quote, m.quote_size, m.raw), None => (b'"', 1, false) };
        let start_char = self.next_char();
        if start_char == b'{' as i32 {
            let peek1 = self.next_char();
            self.backup(peek1);
            self.backup(start_char);
            if peek1 != b'{' as i32 {
                if let Some(m) = self.fstr.last_mut() { m.curly_expr_start += 1; m.in_fstring_mode = false; }
                return self.get();
            }
        } else {
            self.backup(start_char);
        }
        let mut all_quotes = true;
        for _ in 0..qsize {
            let q = self.next_char();
            if q != quote as i32 { self.backup(q); all_quotes = false; break; }
        }
        if all_quotes {
            self.fstr.pop();
            return self.make(FSTRINGEND, start, self.pos, start_line, start_col, self.line_no, self.col);
        }
        let mut end_quote_size = 0i32;
        loop {
            let in_format_spec = match self.fstr.last() { Some(m) => m.in_format_spec && m.curly_expr_start >= 0, None => false };
            if end_quote_size == qsize { break; }
            let c = self.next_char();
            if c == -1 || (qsize == 1 && c == b'\n' as i32) {
                return self.make(FSTRINGMIDDLE, start, self.pos, start_line, start_col, self.line_no, self.col);
            }
            if c == quote as i32 { end_quote_size += 1; continue; } else { end_quote_size = 0; }
            if c == b'{' as i32 {
                let peek = self.next_char();
                if peek != b'{' as i32 || in_format_spec {
                    self.backup(peek); self.backup(c);
                    if let Some(m) = self.fstr.last_mut() { m.curly_expr_start += 1; m.in_fstring_mode = false; m.in_format_spec = false; }
                    return self.make(FSTRINGMIDDLE, start, self.pos, start_line, start_col, self.line_no, self.col);
                }
                return self.make(FSTRINGMIDDLE, start, self.pos - 1, start_line, start_col, self.line_no, self.col - 1);
            } else if c == b'}' as i32 {
                let peek = self.next_char();
                let cursor = match self.fstr.last() { Some(m) => m.curly_depth, None => 0 };
                if peek == b'}' as i32 && !in_format_spec && cursor == 0 {
                    return self.make(FSTRINGMIDDLE, start, self.pos - 1, start_line, start_col, self.line_no, self.col - 1);
                }
                self.backup(peek); self.backup(c);
                if let Some(m) = self.fstr.last_mut() { m.in_fstring_mode = false; m.in_format_spec = false; }
                return self.make(FSTRINGMIDDLE, start, self.pos, start_line, start_col, self.line_no, self.col);
            } else if c == b'\\' as i32 {
                let mut peek = self.next_char();
                if peek == b'\r' as i32 { peek = self.next_char(); }
                if peek == b'{' as i32 || peek == b'}' as i32 {
                    self.backup(peek);
                    continue;
                }
                if !raw && peek == b'N' as i32 {
                    let p2 = self.next_char();
                    if p2 != b'{' as i32 { self.backup(p2); }
                }
            }
        }
        for _ in 0..qsize { self.backup(quote as i32); }
        self.make(FSTRINGMIDDLE, start, self.pos, start_line, start_col, self.line_no, self.col)
    }

    pub fn get(&mut self) -> Tok {
        loop {
            if self.fstr_frame_text() {
                return self.fstring_get();
            }
            if self.at_begin_of_line {
                let (tok, again) = self.handle_indent();
                if let Some(t) = tok { return t; }
                if again { continue; }
            }
            if self.pend_ind != 0 {
                let t = if self.pend_ind < 0 {
                    self.pend_ind += 1;
                    self.make(DEDENT, self.pos, self.pos, self.line_no, -1, self.line_no, -1)
                } else {
                    self.pend_ind -= 1;
                    self.make(INDENT, self.pos, self.pos, self.line_no, -1, self.line_no, -1)
                };
                return t;
            }
            // skip spaces
            let (mut c, mut st_before) = self.next_char_saved();
            while c == 0x20 || c == 0x09 || c == 0x0c { let r = self.next_char_saved(); c = r.0; st_before = r.1; }
            if c == -1 {
                // EOF: an unterminated last line still gets an implicit NEWLINE
                if self.line_had_token && self.level == 0 {
                    self.line_had_token = false;
                    return self.make(NEWLINE, self.pos, self.pos, self.line_no, self.col, self.line_no, self.col + 1);
                }
                if self.indent > 0 { self.pend_ind -= 1; self.indent -= 1; continue; }
                let el = if self.ends_with_newline && self.line_no > 1 { self.line_no - 1 } else { self.line_no };
                return self.make(ENDMARKER, self.pos, self.pos, el, -1, el, -1);
            }
            let start = st_before.0;
            let start_col = st_before.2;
            let start_line = st_before.1;
            let had_token = self.line_had_token;
            if c != b'\n' as i32 { self.line_had_token = true; }

            if c == b'#' as i32 {
                let cstart = (start_line, start_col, start);
                let mut nl = (self.pos, self.line_no, self.col);
                while c != -1 && c != b'\n' as i32 {
                    nl = (self.pos, self.line_no, self.col);
                    c = self.next_char();
                }
                if !had_token {
                    // comment-only line: the whole line disappears, newline included
                    self.at_begin_of_line = true;
                    self.line_had_token = false;
                    continue;
                }
                if c == -1 {
                    self.line_had_token = false;
                    self.at_begin_of_line = true;
                    continue;
                }
                let tok = self.make(NEWLINE, cstart.2, nl.0, cstart.0, cstart.1, nl.1, nl.2 + 1);
                self.at_begin_of_line = true;
                self.line_had_token = false;
                return tok;
            }
            if c == b'\n' as i32 {
                let blank = self.line_is_blank_before(start);
                if blank || self.level > 0 {
                    self.at_begin_of_line = true;
                    self.line_had_token = false;
                    continue;
                }
                let tok = self.make(NEWLINE, start, start, start_line, start_col, start_line, start_col + 1);
                self.at_begin_of_line = true;
                self.line_had_token = false;
                return tok;
            }
            if c == b'\\' as i32 && self.peek() == b'\n' as i32 {
                self.next_char();
                continue; // line continuation
            }
            // f-string prefix: م (D9 85) optionally followed by خ (D8 AE), then a quote
            if is_two_byte_identifier(c as u8) {
                let b1 = c as u8;
                let b2 = if self.pos < self.src.len() { self.src[self.pos] } else { 0 };
                let is_meem = b1 == 0xD9 && b2 == 0x85;
                let is_khaa = b1 == 0xD8 && b2 == 0xAE;
                if is_meem {
                    // م then maybe خ then quote
                    let after_meem = self.pos + 1;
                    let mut qpos = after_meem;
                    let mut raw = false;
                    if qpos + 1 < self.src.len() && self.src[qpos] == 0xD8 && self.src[qpos + 1] == 0xAE {
                        raw = true; qpos += 2;
                    }
                    if qpos < self.src.len() && (self.src[qpos] == b'"' || self.src[qpos] == b'\'') {
                        let quote = self.src[qpos];
                        self.col += (qpos - self.pos) as i32; self.pos = qpos;
                        self.next_char(); // consume quote
                        let mut qsize = 1;
                        if self.peek() == quote as i32 {
                            self.next_char();
                            if self.peek() == quote as i32 { self.next_char(); qsize = 3; }
                            else { self.pos -= 1; self.col -= 1; }
                        }
                        self.fstr.push(FStrMode { quote, quote_size: qsize, curly_depth: 0, curly_expr_start: -1, raw, in_format_spec: false, debug: false, in_fstring_mode: true });
                        return self.make(FSTRINGSTART, start, self.pos, start_line, start_col, self.line_no, self.col);
                    }
                } else if is_khaa || (b1 == 0xD8 && b2 == 0xAB) {
                    // خ (raw string) or ث (bytes string) followed by a quote: prefixed STRING
                    let qpos = self.pos + 1;
                    if qpos < self.src.len() && (self.src[qpos] == b'"' || self.src[qpos] == b'\'') {
                        let quote = self.src[qpos];
                        self.col += (qpos - self.pos) as i32; self.pos = qpos;
                        self.next_char();
                        let end = self.scan_string(quote);
                        return self.make(STRING, start, end, start_line, start_col, self.line_no, self.col);
                    }
                }
            }
            if self.ident_start(c) {
                let mut end = self.pos;
                if is_two_byte_identifier(c as u8) {
                    let c2 = self.next_char();
                    if c2 != -1 { end = self.pos; }
                }
                loop {
                    let p = self.peek();
                    if p == -1 { break; }
                    if is_two_byte_identifier(p as u8) {
                        // Arabic letter: consume lead + second byte when the second byte is in range
                        let second = if self.pos + 1 < self.src.len() { self.src[self.pos + 1] } else { 0 };
                        if !(is_identifier_start(second)) { break; }
                        self.next_char();
                        self.next_char();
                        end = self.pos;
                        continue;
                    }
                    let b = p as u8;
                    if b == b'_' || b.is_ascii_alphanumeric() { self.next_char(); end = self.pos; continue; }
                    break;
                }
                return self.make(NAME, start, end, start_line, start_col, self.line_no, self.col);
            }
            if (c as u8).is_ascii_digit() {
                let end = self.scan_number();
                return self.make(NUMBER, start, end, start_line, start_col, self.line_no, self.col);
            }
            if c == b'\'' as i32 || c == b'"' as i32 {
                let end = self.scan_string(c as u8);
                return self.make(STRING, start, end, start_line, start_col, self.line_no, self.col);
            }
            // operators
            let mut c1 = c;
            if is_two_byte_identifier(c1 as u8) {
                let c2b = self.next_char();
                if c2b != -1 { c1 = c2b; }
            }
            let st0 = self.save();
            let c2 = self.next_char();
            if c2 != -1 {
                let st1 = self.save();
                let c3 = self.next_char();
                if c3 != -1 && three_chars(c1, c2, c3) != OP {
                    return self.make(three_chars(c1, c2, c3), start, self.pos, start_line, start_col, self.line_no, self.col);
                }
                self.restore(st1);
                let tt2 = two_chars(c1, c2);
                if tt2 != OP {
                    return self.make(tt2, start, self.pos, start_line, start_col, self.line_no, self.col);
                }
            }
            self.restore(st0);
            let _ = st0;
            let tt = one_char(c1);
            if tt == COLON && !self.fstr.is_empty() {
                let mut do_it = false;
                if let Some(m) = self.fstr.last_mut() {
                    if m.curly_expr_start >= 0 && m.curly_depth > 0 && m.curly_depth - 1 == m.curly_expr_start { do_it = true; }
                }
                if do_it { if let Some(m) = self.fstr.last_mut() { m.in_format_spec = true; m.in_fstring_mode = true; } }
            }
            if tt == RBRACE && !self.fstr.is_empty() {
                if let Some(m) = self.fstr.last_mut() {
                    if m.curly_depth > 0 { m.curly_depth -= 1; }
                    if m.curly_depth == m.curly_expr_start {
                        m.curly_expr_start -= 1; m.in_fstring_mode = true; m.in_format_spec = false; m.debug = false;
                    }
                }
                if self.level > 0 { self.level -= 1; }
                return self.make(RBRACE, start, self.pos, start_line, start_col, self.line_no, self.col);
            }
            if tt == LPAR || tt == LSQR || tt == LBRACE {
                self.level += 1;
                if !self.fstr.is_empty() { if let Some(m) = self.fstr.last_mut() { m.curly_depth += 1; } }
                if self.paren_stack.len() < MAXLEVEL { self.paren_stack.push(c1 as u8); }
            } else if tt == RPAR || tt == RSQR || tt == RBRACE {
                if self.level > 0 { self.level -= 1; }
                self.paren_stack.pop();
                if !self.fstr.is_empty() {
                    if let Some(m) = self.fstr.last_mut() {
                        if m.curly_depth > 0 { m.curly_depth -= 1; }
                        if tt == RBRACE && m.curly_depth == m.curly_expr_start {
                            m.curly_expr_start -= 1; m.in_fstring_mode = true; m.in_format_spec = false; m.debug = false;
                        }
                    }
                }
            }
            if tt == EQUAL && !self.fstr.is_empty() {
                if let Some(m) = self.fstr.last_mut() { if m.curly_expr_start >= 0 { m.debug = true; } }
            }
            return self.make(tt, start, self.pos, start_line, start_col, self.line_no, self.col);
        }
    }


    fn ident_start(&self, c: i32) -> bool {
        let b = c as u8;
        if b == b'_' || b.is_ascii_alphabetic() { return true; }
        if is_two_byte_identifier(b) {
            let second = if self.pos < self.src.len() { self.src[self.pos] } else { 0 };
            return is_identifier_start(second);
        }
        false
    }

    fn line_is_blank_before(&self, start: usize) -> bool {
        // blank if everything from the line start to this token is whitespace
        let mut i = start;
        while i > 0 {
            i -= 1;
            let b = self.src[i];
            if b == b'\n' { break; }
            if b == b' ' || b == b'\t' || b == 0x0c || b == b'\r' { continue; }
            return false;
        }
        true
    }

    fn handle_indent(&mut self) -> (Option<Tok>, bool) {
        let mut col = 0i32;
        let mut alt_col = 0i32;
        self.at_begin_of_line = false;
        let mut c;
        loop {
            c = self.next_char();
            if c == 0x20 { col += 1; alt_col += 1; }
            else if c == 0x09 { col = (col / 8 + 1) * 8; alt_col = (alt_col / 1 + 1) * 1; }
            else if c == 0x0c { col = 0; alt_col = 0; }
            else { break; }
        }
        self.backup(c);
        let mut blank = false;
        if c == -1 || c == b'#' as i32 || c == b'\n' as i32 || c == b'\r' as i32 { blank = true; }
        if !blank && self.level == 0 {
            let cur = self.ind_stack[self.indent];
            if col == cur {
                // ok
            } else if col > cur {
                if self.indent + 1 >= MAXINDENT { return (Some(self.make(ERRORTOKEN, self.pos, self.pos, self.line_no, self.col, self.line_no, self.col)), false); }
                self.pend_ind += 1;
                self.indent += 1;
                if self.indent < MAXINDENT { self.ind_stack.insert(self.indent, col); self.alter_ind_stack.insert(self.indent, alt_col); }
            } else {
                while self.indent > 0 && col < self.ind_stack[self.indent] {
                    self.pend_ind -= 1;
                    self.indent -= 1;
                }
                if col != self.ind_stack[self.indent] {
                    return (Some(self.make(ERRORTOKEN, self.pos, self.pos, self.line_no, self.col, self.line_no, self.col)), false);
                }
            }
        }
        (None, true)
    }

    fn scan_number(&mut self) -> usize {
        let mut end = self.pos;
        if self.src[self.pos - 1] == b'0' {
            let b1 = *self.src.get(self.pos).unwrap_or(&0);
            if is_two_byte_identifier(b1) {
                let b2 = *self.src.get(self.pos + 1).unwrap_or(&0);
                let base = match b2 { 171u8 => b'b', 133u8 => b'o', 179u8 => b'x', _ => 0 };
                if base != 0 {
                    self.next_char(); self.next_char();
                    end = self.pos;
                    loop {
                        let p = self.peek();
                        if p == -1 { break; }
                        let b = p as u8;
                        let ok = if base == b'b' { b == b'0' || b == b'1' || b == b'_' }
                            else if base == b'o' { (b >= b'0' && b < b'8') || b == b'_' }
                            else { b.is_ascii_hexdigit() || b == b'_' };
                        if ok { self.next_char(); end = self.pos; continue; }
                        if base == b'x' && is_two_byte_identifier(b) {
                            self.next_char();
                            if self.next_char() == -1 { break; }
                            end = self.pos;
                            continue;
                        }
                        break;
                    }
                    return end;
                }
            }
        }
        // hex/oct/bin
        if self.peek() == b'x' as i32 || self.peek() == b'X' as i32
            || self.peek() == b'o' as i32 || self.peek() == b'O' as i32
            || self.peek() == b'b' as i32 || self.peek() == b'B' as i32 {
            self.next_char();
            loop {
                let p = self.peek();
                if p == -1 { break; }
                let b = p as u8;
                if b.is_ascii_hexdigit() || b == b'_' { self.next_char(); end = self.pos; } else { break; }
            }
            return end;
        }
        loop {
            let p = self.peek();
            if p == -1 { break; }
            let b = p as u8;
            if b.is_ascii_digit() || b == b'_' { self.next_char(); end = self.pos; continue; }
            break;
        }
        // fraction
        if self.peek() == b'.' as i32 {
            let save = self.pos;
            self.next_char();
            if (self.peek() as u8).is_ascii_digit() {
                loop {
                    let p = self.peek();
                    if p == -1 { break; }
                    let b = p as u8;
                    if b.is_ascii_digit() || b == b'_' { self.next_char(); end = self.pos; continue; }
                    break;
                }
            } else {
                let p = self.peek();
                let idStart = p == -1
                    || (p as u8).is_ascii_alphabetic()
                    || p == b'_' as i32
                    || (p as u8) >= 0x80;
                if idStart {
                    // `5.` is a float (the C++ scanner takes it and prints 5.0). `5.لا`
                    // is an error there too, reported at parse time: take the dot into
                    // the number and leave the identifier bare, so the parser sees two
                    // expressions with no operator instead of an attribute access.
                    end = self.pos;
                } else {
                    self.pos = save;
                }
            }
        }
        // exponent
        if self.peek() == b'e' as i32 || self.peek() == b'E' as i32 {
            let save = self.pos;
            self.next_char();
            let s = self.peek();
            if s == b'+' as i32 || s == b'-' as i32 { self.next_char(); }
            if (self.peek() as u8).is_ascii_digit() {
                loop {
                    let p = self.peek();
                    if p == -1 { break; }
                    let b = p as u8;
                    if b.is_ascii_digit() { self.next_char(); end = self.pos; continue; }
                    break;
                }
            } else { self.pos = save; }
        }
        end
    }

    fn scan_string(&mut self, quote: u8) -> usize {
        // triple?
        let mut qsize = 1;
        let p1 = self.peek();
        if p1 == quote as i32 {
            self.next_char();
            let p2 = self.peek();
            if p2 == quote as i32 { self.next_char(); qsize = 3; }
            else { self.backup(p1); }
        }
        loop {
            let c = self.next_char();
            if c == -1 { return self.pos; }
            if c == b'\\' as i32 { self.next_char(); continue; }
            if c == quote as i32 {
                if qsize == 1 { return self.pos; }
                let mut n = 1;
                while n < qsize && self.peek() == quote as i32 { self.next_char(); n += 1; }
                if n == qsize { return self.pos; }
                continue;
            }
            if c == b'\n' as i32 && qsize == 1 { return self.pos; }
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("usage: alif-lex <file>");
    let mut src = Vec::new();
    std::fs::File::open(&path).unwrap().read_to_end(&mut src).unwrap();
    if std::env::var("ALIF_LEX_BENCH").is_ok() {
        let mut best = f64::MAX;
        let mut count = 0usize;
        for _ in 0..5 {
            let t0 = std::time::Instant::now();
            let mut lx = Lexer::new(src.clone());
            count = 0;
            loop {
                let t = lx.get();
                count += 1;
                if t.ttype == ENDMARKER || t.ttype == ERRORTOKEN { break; }
            }
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            if ms < best { best = ms; }
            println!("run {}: {:.1} ms ({} tokens)", count, ms, count);
        }
        println!("best {:.1} ms, tokens {}", best, count);
        return;
    }
    let mut lx = Lexer::new(src.clone());
    let mut out = String::new();
    for _ in 0..2_000_000 {
        let t = lx.get();
        let slice = if t.end >= t.start && t.end <= src.len() { String::from_utf8_lossy(&src[t.start..t.end]).to_string() } else { String::new() };
        out.push_str(&format!("{} {} {} {} {} |{}|\n", t.ttype, t.line, t.col, t.end_line, t.end_col, slice));
        if t.ttype == ENDMARKER || t.ttype == ERRORTOKEN { break; }
    }
    print!("{}", out);
}
