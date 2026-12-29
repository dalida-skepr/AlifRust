// repr(C) mirrors of AlifCore's TokenState / AlifToken / TokenizerMode.
// Layout must match source/AlifCore/Include/Main/AlifTokenState.h exactly:
// verified with `tools` offsets dump (see layout()).
#![allow(non_snake_case, non_camel_case_types, dead_code)]

use core::ffi::c_void;

pub const MAXINDENT: usize = 100;
pub const MAXLEVEL: usize = 200;
pub const MAXFSTRING_LEVEL: usize = 150;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlifToken {
    pub level: i32,
    pub lineNo: i32,
    pub colOffset: i32,
    pub endLineNo: i32,
    pub endColOffset: i32,
    pub start: *const u8,
    pub end: *const u8,
    pub data: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TokenizerMode {
    pub type_: i32,
    pub curlyBracDepth: i32,
    pub curlyBracExprStartDepth: i32,
    pub fStringQuote: u8,
    pub fStringQuoteSize: i32,
    pub fStringRaw: i32,
    pub fStringStart: *const u8,
    pub fStringMultiLineStart: *const u8,
    pub fStringLineStart: i32,
    pub fStringStartOffset: isize,
    pub fStringMultiLineStartOffset: isize,
    pub lastExprSize: isize,
    pub lastExprEnd: isize,
    pub lastExprBuff: *mut u8,
    pub fStringDebug: i32,
    pub inFormatSpec: i32,
}

pub type UnderflowFn = Option<unsafe extern "C" fn(*mut TokenState) -> i32>;

#[repr(C)]
pub struct TokenState {
    pub buf: *mut u8,
    pub cur: *mut u8,
    pub inp: *mut u8,
    pub interactive: i32,
    pub interactiveSrcStart: *mut u8,
    pub interactiveSrcEnd: *mut u8,
    pub start: *const u8,
    pub end: *const u8,
    pub done: i32,
    pub fp: *mut c_void,
    pub tabSize: i32,
    pub indent: i32,
    pub indStack: [i32; MAXINDENT],
    pub atBeginOfLine: i32,
    pub pendInd: i32,
    pub prompt: *const u8,
    pub nextPrompt: *const u8,
    pub lineNo: i32,
    pub firstLineNo: i32,
    pub startingColOffset: i32,
    pub colOffset: i32,
    pub level: i32,
    pub parenStack: [u8; MAXLEVEL],
    pub parenLineNoStack: [i32; MAXLEVEL],
    pub parenColStack: [i32; MAXLEVEL],
    pub fn_: *mut c_void,
    pub alterIndStack: [i32; MAXINDENT],
    pub decodingState: i32,
    pub decodingErred: i32,
    pub encoding: *mut u8,
    pub contLine: i32,
    pub lineStart: *const u8,
    pub multiLineStart: *const u8,
    pub decodingReadline: *mut c_void,
    pub decodingBuffer: *mut c_void,
    pub readline: *mut c_void,
    pub enc: *const u8,
    pub string: *mut u8,
    pub input: *mut u8,
    pub comment: i32,
    pub interactiveUnderflow: i32,
    pub underflow: UnderflowFn,
    pub tokModeStack: [TokenizerMode; MAXFSTRING_LEVEL],
    pub tokModeStackIndex: i32,
    pub tokExtraTokens: i32,
    pub commentNewline: i32,
    pub implicitNewline: i32,
}

#[no_mangle]
pub extern "C" fn alifRustLexer_layout(out: *mut usize) {
    unsafe {
        let v = out;
        let mut i = 0usize;
        macro_rules! put { ($e:expr) => { { *v.add(i) = $e; i += 1; } } }
        put!(core::mem::size_of::<AlifToken>());
        put!(core::mem::offset_of!(AlifToken, level));
        put!(core::mem::offset_of!(AlifToken, lineNo));
        put!(core::mem::offset_of!(AlifToken, colOffset));
        put!(core::mem::offset_of!(AlifToken, endLineNo));
        put!(core::mem::offset_of!(AlifToken, endColOffset));
        put!(core::mem::offset_of!(AlifToken, start));
        put!(core::mem::offset_of!(AlifToken, end));
        put!(core::mem::offset_of!(AlifToken, data));
        put!(core::mem::size_of::<TokenizerMode>());
        put!(core::mem::offset_of!(TokenizerMode, type_));
        put!(core::mem::offset_of!(TokenizerMode, curlyBracDepth));
        put!(core::mem::offset_of!(TokenizerMode, curlyBracExprStartDepth));
        put!(core::mem::offset_of!(TokenizerMode, fStringQuote));
        put!(core::mem::offset_of!(TokenizerMode, fStringQuoteSize));
        put!(core::mem::offset_of!(TokenizerMode, fStringRaw));
        put!(core::mem::offset_of!(TokenizerMode, fStringStart));
        put!(core::mem::offset_of!(TokenizerMode, fStringMultiLineStart));
        put!(core::mem::offset_of!(TokenizerMode, fStringLineStart));
        put!(core::mem::offset_of!(TokenizerMode, fStringStartOffset));
        put!(core::mem::offset_of!(TokenizerMode, fStringMultiLineStartOffset));
        put!(core::mem::offset_of!(TokenizerMode, lastExprSize));
        put!(core::mem::offset_of!(TokenizerMode, lastExprEnd));
        put!(core::mem::offset_of!(TokenizerMode, lastExprBuff));
        put!(core::mem::offset_of!(TokenizerMode, fStringDebug));
        put!(core::mem::offset_of!(TokenizerMode, inFormatSpec));
        put!(core::mem::size_of::<TokenState>());
        put!(core::mem::offset_of!(TokenState, buf));
        put!(core::mem::offset_of!(TokenState, cur));
        put!(core::mem::offset_of!(TokenState, inp));
        put!(core::mem::offset_of!(TokenState, interactive));
        put!(core::mem::offset_of!(TokenState, interactiveSrcStart));
        put!(core::mem::offset_of!(TokenState, interactiveSrcEnd));
        put!(core::mem::offset_of!(TokenState, start));
        put!(core::mem::offset_of!(TokenState, end));
        put!(core::mem::offset_of!(TokenState, done));
        put!(core::mem::offset_of!(TokenState, fp));
        put!(core::mem::offset_of!(TokenState, tabSize));
        put!(core::mem::offset_of!(TokenState, indent));
        put!(core::mem::offset_of!(TokenState, indStack));
        put!(core::mem::offset_of!(TokenState, atBeginOfLine));
        put!(core::mem::offset_of!(TokenState, pendInd));
        put!(core::mem::offset_of!(TokenState, prompt));
        put!(core::mem::offset_of!(TokenState, nextPrompt));
        put!(core::mem::offset_of!(TokenState, lineNo));
        put!(core::mem::offset_of!(TokenState, firstLineNo));
        put!(core::mem::offset_of!(TokenState, startingColOffset));
        put!(core::mem::offset_of!(TokenState, colOffset));
        put!(core::mem::offset_of!(TokenState, level));
        put!(core::mem::offset_of!(TokenState, parenStack));
        put!(core::mem::offset_of!(TokenState, parenLineNoStack));
        put!(core::mem::offset_of!(TokenState, parenColStack));
        put!(core::mem::offset_of!(TokenState, fn_));
        put!(core::mem::offset_of!(TokenState, alterIndStack));
        put!(core::mem::offset_of!(TokenState, decodingState));
        put!(core::mem::offset_of!(TokenState, decodingErred));
        put!(core::mem::offset_of!(TokenState, encoding));
        put!(core::mem::offset_of!(TokenState, contLine));
        put!(core::mem::offset_of!(TokenState, lineStart));
        put!(core::mem::offset_of!(TokenState, multiLineStart));
        put!(core::mem::offset_of!(TokenState, decodingReadline));
        put!(core::mem::offset_of!(TokenState, decodingBuffer));
        put!(core::mem::offset_of!(TokenState, readline));
        put!(core::mem::offset_of!(TokenState, enc));
        put!(core::mem::offset_of!(TokenState, string));
        put!(core::mem::offset_of!(TokenState, input));
        put!(core::mem::offset_of!(TokenState, comment));
        put!(core::mem::offset_of!(TokenState, interactiveUnderflow));
        put!(core::mem::offset_of!(TokenState, underflow));
        put!(core::mem::offset_of!(TokenState, tokModeStack));
        put!(core::mem::offset_of!(TokenState, tokModeStackIndex));
        put!(core::mem::offset_of!(TokenState, tokExtraTokens));
        put!(core::mem::offset_of!(TokenState, commentNewline));
        put!(core::mem::offset_of!(TokenState, implicitNewline));
    }
}

// ---------------------------------------------------------------- tokenizer core
// Transcription of AlifCore/Objects/AlifLexer.cpp (tok_nextChar, tok_backup,
// tokGet_normalMode, tokGet_fStringMode) operating on the real TokenState.
use core::ptr::{null, null_mut};

pub const ENDMARKER: i32 = 0;
pub const NAME: i32 = 1;
pub const NUMBER: i32 = 2;
pub const STRING: i32 = 3;
pub const NEWLINE: i32 = 4;
pub const INDENT: i32 = 5;
pub const DEDENT: i32 = 6;
pub const LPAR: i32 = 7;
pub const RPAR: i32 = 8;
pub const LSQR: i32 = 9;
pub const RSQR: i32 = 10;
pub const COLON: i32 = 11;
pub const COMMA: i32 = 12;
pub const SEMI: i32 = 13;
pub const PLUS: i32 = 14;
pub const MINUS: i32 = 15;
pub const STAR: i32 = 16;
pub const DOT: i32 = 17;
pub const EQUAL: i32 = 18;
pub const AMPER: i32 = 19;
pub const LSHIFTEQUAL: i32 = 20;
pub const RSHIFTEQUAL: i32 = 21;
pub const STARVBAREQUAL: i32 = 22;
pub const VBAREQUAL: i32 = 23;
pub const AMPEREQUAL: i32 = 24;
pub const DOUBLESLASHEQUAL: i32 = 25;
pub const SLASHSTAREQUAL: i32 = 26;
pub const CIRCUMFLEXEQUAL: i32 = 27;
pub const SLASHEQUAL: i32 = 29;
pub const STAREQUAL: i32 = 30;
pub const MINUSEQUAL: i32 = 31;
pub const PLUSEQUAL: i32 = 32;
pub const DOUBLESTAR: i32 = 33;
pub const EQUALEQUAL: i32 = 34;
pub const NOTEQUAL: i32 = 35;
pub const LESSEQUAL: i32 = 36;
pub const LESSTHAN: i32 = 37;
pub const GREATEREQUAL: i32 = 38;
pub const GREATERTHAN: i32 = 39;
pub const VBAR: i32 = 40;
pub const STARVBAR: i32 = 41;
pub const RSHIFT: i32 = 42;
pub const LSHIFT: i32 = 43;
pub const TILDE: i32 = 44;
pub const DOUBLESLASH: i32 = 45;
pub const SLASH: i32 = 46;
pub const SLASHSTAR: i32 = 47;
pub const CIRCUMFLEX: i32 = 48;
pub const SLASHCIRCUMFLEX: i32 = 49;
pub const LBRACE: i32 = 50;
pub const RBRACE: i32 = 51;
pub const AT: i32 = 52;
pub const EXCLAMATION: i32 = 53;
pub const OP: i32 = 54;
pub const ELLIPSIS: i32 = 55;
pub const TYPE_COMMENT: i32 = 56;
pub const COMMENT: i32 = 57;
pub const FSTRINGSTART: i32 = 58;
pub const FSTRINGMIDDLE: i32 = 59;
pub const FSTRINGEND: i32 = 60;
pub const NL: i32 = 61;
pub const ERRORTOKEN: i32 = 62;

const E_OK: i32 = 10;
const E_EOF: i32 = 11;
const E_DEDENT: i32 = 21;
const E_TOODEEP: i32 = 20;
const E_ERROR: i32 = 17;
const E_LINECONT: i32 = 25;
const E_COLUMNOVERFLOW: i32 = 29;
const EOF: i32 = -1;
const ALTTABSIZE: i32 = 1;
const MAX_EXPR_NESTING: i32 = 3;

#[inline]
fn charmask(c: i32) -> u8 { (c & 0xff) as u8 }

#[inline]
fn is_identifier_start(c: i32) -> bool {
    let c = c;
    (c >= 161 && c <= 191) || (c >= 128 && c <= 138) || c == b'_' as i32
}
#[inline]
fn is_identifier_char(c: i32) -> bool {
    is_identifier_start(c) || (c >= b'0' as i32 && c <= b'9' as i32)
        || (c >= b'A' as i32 && c <= b'Z' as i32) || (c >= b'a' as i32 && c <= b'z' as i32)
}
#[inline]
fn is_2byte(c: i32) -> bool { c == 216 || c == 217 }
#[inline]
fn is_digit(c: i32) -> bool { c >= b'0' as i32 && c <= b'9' as i32 }
#[inline]
fn is_xdigit(c: i32) -> bool {
    is_digit(c) || (c >= b'a' as i32 && c <= b'f' as i32) || (c >= b'A' as i32 && c <= b'F' as i32)
}
#[inline]
fn is_stringlit(t: i32) -> bool {
    t == STRING || t == FSTRINGSTART || t == FSTRINGMIDDLE || t == FSTRINGEND
}

unsafe fn tok_next_char(s: &mut TokenState) -> i32 {
    loop {
        if s.cur != s.inp {
            if (s.colOffset as u32) >= i32::MAX as u32 { s.done = E_COLUMNOVERFLOW; return EOF; }
            s.colOffset += 1;
            let c = *s.cur;
            s.cur = s.cur.add(1);
            return (c & 0xff) as i32;
        }
        if s.done != E_OK { return EOF; }
        let f = match s.underflow { Some(f) => f, None => return EOF };
        let rc = f(s as *mut TokenState);
        if rc == 0 { s.cur = s.inp; return EOF; }
        s.lineStart = s.cur;
    }
}

unsafe fn tok_backup(s: &mut TokenState, c: i32) {
    if c != EOF {
        s.cur = s.cur.sub(1);
        s.colOffset -= 1;
    }
}

unsafe fn setup_token(s: &mut TokenState, t: &mut AlifToken, tt: i32, pstart: *const u8, pend: *const u8) -> i32 {
    t.level = s.level;
    t.lineNo = if is_stringlit(tt) { s.firstLineNo } else { s.lineNo };
    t.endLineNo = s.lineNo;
    t.colOffset = -1;
    t.endColOffset = -1;
    t.start = pstart;
    t.end = pend;
    if !pstart.is_null() && !pend.is_null() {
        t.colOffset = s.startingColOffset;
        t.endColOffset = s.colOffset;
    }
    tt
}

extern "C" {
    fn alifRust_syntaxError(s: *mut TokenState, msg: *const u8) -> i32;
    fn alifRust_indentError(s: *mut TokenState) -> i32;
    fn alifRust_updateFStringExpr(s: *mut TokenState, cur: i32) -> i32;
    fn alifRust_setFStringExpr(s: *mut TokenState, t: *mut AlifToken, c: i32) -> i32;
}

unsafe fn syntax_error(s: &mut TokenState, msg: &str) -> i32 {
    let mut buf = msg.as_bytes().to_vec();
    buf.push(0);
    alifRust_syntaxError(s as *mut TokenState, buf.as_ptr())
}

unsafe fn err_tok(s: &mut TokenState, t: &mut AlifToken, msg: &str) -> i32 {
    let tt = syntax_error(s, msg);
    setup_token(s, t, tt, null(), null())
}

unsafe fn get_mode(s: &mut TokenState) -> *mut TokenizerMode {
    &mut s.tokModeStack[s.tokModeStackIndex as usize] as *mut TokenizerMode
}

unsafe fn mode_inside_fstring(s: &TokenState) -> bool { s.tokModeStackIndex > 0 }

unsafe fn tok_continuation_line(s: &mut TokenState) -> i32 {
    let mut c = tok_next_char(s);
    if c == b'\r' as i32 { c = tok_next_char(s); }
    if c != b'\n' as i32 { s.done = E_LINECONT; return -1; }
    c = tok_next_char(s);
    if c == EOF { s.done = E_EOF; s.cur = s.inp; return -1; }
    tok_backup(s, c);
    c
}

unsafe fn one_char(c: i32) -> i32 {
    match c {
        0x28 => LPAR, 0x29 => RPAR, 0x5b => LSQR, 0x5d => RSQR,
        0x2a => STAR, 0x2b => PLUS, 0x2d => MINUS, 0x2e => DOT,
        0x3a => COLON, 0x2c => COMMA, 0x3b => SEMI,
        140 => COMMA, 155 => SEMI,
        0x26 => AMPER, 0x3e => LESSTHAN, 0x3d => EQUAL, 0x3c => GREATERTHAN,
        0x21 => EXCLAMATION, 0x5c => SLASH, 0x5e => CIRCUMFLEX,
        0x7b => LBRACE, 0x7d => RBRACE, 0x7c => VBAR, 0x7e => TILDE, 0x40 => AT,
        _ => OP,
    }
}
unsafe fn two_chars(c1: i32, c2: i32) -> i32 {
    match c1 {
        0x21 => if c2 == 0x3d { NOTEQUAL } else { OP },
        0x26 => if c2 == 0x3d { AMPEREQUAL } else { OP },
        0x2a => if c2 == 0x2a { DOUBLESTAR } else if c2 == 0x3d { STAREQUAL } else if c2 == 0x7c { STARVBAR } else { OP },
        0x2b => if c2 == 0x3d { PLUSEQUAL } else { OP },
        0x2d => if c2 == 0x3d { MINUSEQUAL } else { OP },
        0x5c => if c2 == 0x5c { DOUBLESLASH } else if c2 == 0x3d { SLASHEQUAL } else if c2 == 0x2a { SLASHSTAR } else { OP },
        0x3c => if c2 == 0x3c { LSHIFT } else if c2 == 0x3d { LESSEQUAL } else { OP },
        0x3d => if c2 == 0x3d { EQUALEQUAL } else { OP },
        0x3e => if c2 == 0x3d { GREATEREQUAL } else if c2 == 0x3e { RSHIFT } else { OP },
        0x5e => if c2 == 0x3d { CIRCUMFLEXEQUAL } else { OP },
        0x7c => if c2 == 0x3d { VBAREQUAL } else { OP },
        _ => OP,
    }
}
unsafe fn three_chars(c1: i32, c2: i32, c3: i32) -> i32 {
    match c1 {
        0x5c => if c2 == 0x5c { if c3 == 0x3d { DOUBLESLASHEQUAL } else { OP } }
                 else if c2 == 0x2a { if c3 == 0x3d { SLASHSTAREQUAL } else { OP } } else { OP },
        0x3c => if c2 == 0x3c { if c3 == 0x3d { LSHIFTEQUAL } else { OP } } else { OP },
        0x3e => if c2 == 0x3e { if c3 == 0x3d { RSHIFTEQUAL } else { OP } } else { OP },
        0x2a => if c2 == 0x7c { if c3 == 0x3d { STARVBAREQUAL } else { OP } } else { OP },
        _ => OP,
    }
}

unsafe fn tok_decimal_tail(s: &mut TokenState) -> i32 {
    loop {
        let mut c;
        loop { c = tok_next_char(s); if !is_digit(c) { break; } }
        if c != b'_' as i32 { return c; }
        c = tok_next_char(s);
        if !is_digit(c) { tok_backup(s, c); return syntax_error(s, "رقم عشري غير صحيح"); }
    }
}

unsafe fn verify_end_of_number(s: &mut TokenState, c: i32, kind: &str) -> i32 {
    if s.tokExtraTokens != 0 { return 1; }
    if c < 128 && is_identifier_char(c) {
        tok_backup(s, c);
        syntax_error(s, &format!("تركيب {} غير صحيح", kind));
        return 0;
    }
    1
}

unsafe fn normal_get(s: &mut TokenState, t: &mut AlifToken) -> i32 {
    let mut pstart: *const u8 = null();
    let mut pend: *const u8 = null();
    'nextline: loop {
        s.start = null();
        s.startingColOffset = -1;
        let mut blank_line: i32 = 0;
        if s.atBeginOfLine != 0 {
            let mut col: i32 = 0;
            let mut alt_col: i32 = 0;
            s.atBeginOfLine = 0;
            let mut cont_line_col: i32 = 0;
            let mut c: i32;
            loop {
                c = tok_next_char(s);
                if c == b' ' as i32 { col += 1; alt_col += 1; }
                else if c == b'\t' as i32 {
                    col = (col / s.tabSize + 1) * s.tabSize;
                    alt_col = (alt_col / ALTTABSIZE + 1) * ALTTABSIZE;
                } else if c == 12 { col = 0; alt_col = 0; }
                else if c == b'/' as i32 {
                    if cont_line_col == 0 { cont_line_col = col; }
                    c = tok_continuation_line(s);
                    if c == -1 { return setup_token(s, t, ERRORTOKEN, pstart, pend); }
                } else { break; }
            }
            tok_backup(s, c);
            if c == b'#' as i32 || c == b'\n' as i32 || c == b'\r' as i32 {
                if col == 0 && c == b'\n' as i32 && !s.prompt.is_null() { blank_line = 0; }
                else if !s.prompt.is_null() && s.lineNo == 1 { blank_line = 0; col = 0; alt_col = 0; }
                else { blank_line = 1; }
            }
            if blank_line == 0 && s.level == 0 {
                let colf = if cont_line_col != 0 { cont_line_col } else { col };
                let altf = if cont_line_col != 0 { cont_line_col } else { alt_col };
                let ind = s.indent as usize;
                if colf == s.indStack[ind] {
                    if altf != s.alterIndStack[ind] {
                        let e = alifRust_indentError(s as *mut TokenState);
                        return setup_token(s, t, e, pstart, pend);
                    }
                } else if colf > s.indStack[ind] {
                    if s.indent + 1 >= MAXINDENT as i32 { s.done = E_TOODEEP; s.cur = s.inp; return setup_token(s, t, ERRORTOKEN, pstart, pend); }
                    if altf <= s.alterIndStack[ind] {
                        let e = alifRust_indentError(s as *mut TokenState);
                        return setup_token(s, t, e, pstart, pend);
                    }
                    s.pendInd += 1;
                    s.indent += 1;
                    s.indStack[s.indent as usize] = colf;
                    s.alterIndStack[s.indent as usize] = altf;
                } else {
                    while s.indent > 0 && colf < s.indStack[s.indent as usize] { s.pendInd -= 1; s.indent -= 1; }
                    if colf != s.indStack[s.indent as usize] { s.done = E_DEDENT; s.cur = s.inp; return setup_token(s, t, ERRORTOKEN, pstart, pend); }
                    if altf != s.alterIndStack[s.indent as usize] {
                        let e = alifRust_indentError(s as *mut TokenState);
                        return setup_token(s, t, e, pstart, pend);
                    }
                }
            }
        }
        s.start = s.cur;
        s.startingColOffset = s.colOffset;
        if s.pendInd != 0 {
            if s.pendInd < 0 {
                if s.tokExtraTokens != 0 { pstart = s.cur; pend = s.cur; }
                s.pendInd += 1;
                return setup_token(s, t, DEDENT, pstart, pend);
            } else {
                if s.tokExtraTokens != 0 { pstart = s.buf; pend = s.cur; }
                s.pendInd -= 1;
                return setup_token(s, t, INDENT, pstart, pend);
            }
        }
        let mut c = tok_next_char(s);
        tok_backup(s, c);
        'again: loop {
            s.start = null();
            loop {
                c = tok_next_char(s);
                if !(c == b' ' as i32 || c == b'\t' as i32 || c == 12) { break; }
            }
            s.start = if s.cur.is_null() { null() } else { s.cur.sub(1) };
            s.startingColOffset = s.colOffset - 1;
            if c == b'#' as i32 {
                while c != EOF && c != b'\n' as i32 && c != b'\r' as i32 { c = tok_next_char(s); }
                if s.tokExtraTokens != 0 {
                    tok_backup(s, c);
                    pstart = s.start; pend = s.cur;
                    s.commentNewline = blank_line;
                    return setup_token(s, t, COMMENT, pstart, pend);
                }
            }
            if c == EOF {
                if s.level != 0 { return setup_token(s, t, ERRORTOKEN, pstart, pend); }
                return setup_token(s, t, if s.done == E_EOF { ENDMARKER } else { ERRORTOKEN }, pstart, pend);
            }
            // identifier (with ف-string / string prefixes)
            let mut cc = c;
            let was_2byte = is_2byte(cc);
            if was_2byte { cc = tok_next_char(s); }
            if is_identifier_start(cc) {
                let mut b_ = 0; let mut r_ = 0; let mut f_ = 0;
                loop {
                    if b_ == 0 && r_ == 0 && f_ == 0 && cc == 171 { b_ = 1; }
                    else if r_ == 0 && cc == 0xAE { r_ = 1; }
                    else if f_ == 0 && b_ == 0 && cc == 0x85 { f_ = 1; }
                    else { break; }
                    cc = tok_next_char(s);
                    if cc == b'"' as i32 || cc == b'\'' as i32 {
                        if f_ != 0 { return fstring_quote(s, t, cc); }
                        return letter_quote(s, t, cc, pstart);
                    }
                    if is_2byte(cc) { cc = tok_next_char(s); }
                }
                while is_identifier_char(cc) {
                    cc = tok_next_char(s);
                    if is_2byte(cc) { cc = tok_next_char(s); }
                }
                tok_backup(s, cc);
                if cc > 126 { tok_backup(s, cc); }
                pstart = s.start; pend = s.cur;
                return setup_token(s, t, NAME, pstart, pend);
            }
            if was_2byte { c = cc; }
            if c == b'\r' as i32 { c = tok_next_char(s); }
            if c == b'\n' as i32 {
                s.atBeginOfLine = 1;
                if blank_line != 0 || s.level > 0 {
                    if s.tokExtraTokens != 0 {
                        if s.commentNewline != 0 { s.commentNewline = 0; }
                        pstart = s.start; pend = s.cur;
                        return setup_token(s, t, NL, pstart, pend);
                    }
                    continue 'nextline;
                }
                if s.commentNewline != 0 && s.tokExtraTokens != 0 {
                    s.commentNewline = 0;
                    pstart = s.start; pend = s.cur;
                    return setup_token(s, t, NL, pstart, pend);
                }
                pstart = s.start; pend = s.cur.sub(1);
                s.contLine = 0;
                return setup_token(s, t, NEWLINE, pstart, pend);
            }
            // period
            if c == b'.' as i32 {
                c = tok_next_char(s);
                if is_digit(c) { return number_fraction(s, t, pstart); }
                else if c == b'.' as i32 {
                    c = tok_next_char(s);
                    if c == b'.' as i32 {
                        pstart = s.start; pend = s.cur;
                        return setup_token(s, t, ELLIPSIS, pstart, pend);
                    }
                    tok_backup(s, c);
                    tok_backup(s, b'.' as i32);
                } else { tok_backup(s, c); }
                pstart = s.start; pend = s.cur;
                return setup_token(s, t, DOT, pstart, pend);
            }
            if is_digit(c) { return number_token(s, t, c, pstart); }
            if c == b'\'' as i32 || c == b'"' as i32 { return letter_quote(s, t, c, pstart); }
            if c == b'/' as i32 {
                let cc2 = tok_continuation_line(s);
                if cc2 == -1 { return setup_token(s, t, ERRORTOKEN, pstart, pend); }
                s.contLine = 1;
                continue 'again;
            }
            // punctuation / operators
            let is_punctuation = c == b':' as i32 || c == b'}' as i32 || c == b'!' as i32;
            if is_punctuation && mode_inside_fstring(s) {
                let m = get_mode(s);
                if (*m).curlyBracExprStartDepth >= 0 {
                    let cursor = (*m).curlyBracDepth - if c != b'{' as i32 { 1 } else { 0 };
                    let in_format = (*m).inFormatSpec != 0;
                    let cursor_in_format_with_debug = cursor == 1 && ((*m).fStringDebug != 0 || in_format);
                    let cursor_valid = cursor == 0 || cursor_in_format_with_debug;
                    let _ = cursor_valid;
                    if cursor == 0 {
                        if alifRust_updateFStringExpr(s as *mut TokenState, c) == 0 {
                            return setup_token(s, t, ENDMARKER, pstart, pend);
                        }
                        if c != b'{' as i32 && alifRust_setFStringExpr(s as *mut TokenState, t, c) != 0 {
                            return setup_token(s, t, ERRORTOKEN, pstart, pend);
                        }
                    }
                    if c == b':' as i32 && cursor == (*m).curlyBracExprStartDepth {
                        (*m).type_ = 1;
                        (*m).inFormatSpec = 1;
                        pstart = s.start; pend = s.cur;
                        return setup_token(s, t, one_char(c), pstart, pend);
                    }
                }
            }
            {
                let c2 = tok_next_char(s);
                let mut current = two_chars(c, c2);
                if current != OP {
                    let c3 = tok_next_char(s);
                    let t3 = three_chars(c, c2, c3);
                    if t3 != OP { current = t3; } else { tok_backup(s, c3); }
                    pstart = s.start; pend = s.cur;
                    return setup_token(s, t, current, pstart, pend);
                }
                tok_backup(s, c2);
            }
            match c {
                0x28 | 0x5b | 0x7b => {
                    if s.level >= MAXLEVEL as i32 { return err_tok(s, t, "تم تجاوز الحد الاقصى لتداخل الاقواس"); }
                    s.parenStack[s.level as usize] = c as u8;
                    s.parenLineNoStack[s.level as usize] = s.lineNo;
                    s.parenColStack[s.level as usize] = (s.start.offset_from(s.lineStart)) as i32;
                    s.level += 1;
                    if mode_inside_fstring(s) { (*get_mode(s)).curlyBracDepth += 1; }
                }
                0x29 | 0x5d | 0x7d => {
                    if mode_inside_fstring(s) {
                        let m = get_mode(s);
                        if (*m).curlyBracDepth == 0 && c == b'}' as i32 {
                            return err_tok(s, t, "نص_منسق: إشارة '}' غير مسموحة");
                        }
                    }
                    if s.tokExtraTokens == 0 && s.level == 0 { return err_tok(s, t, &format!("عدم تطابق '{}'", (c & 0xff) as u8 as char)); }
                    if s.level > 0 {
                        s.level -= 1;
                        let opening = s.parenStack[s.level as usize] as i32;
                        let ok = (opening == 0x28 && c == 0x29) || (opening == 0x5b && c == 0x5d) || (opening == 0x7b && c == 0x7d);
                        if s.tokExtraTokens == 0 && !ok {
                            let line = s.parenLineNoStack[s.level as usize];
                            let ch = (c & 0xff) as u8 as char;
                            let op = (opening & 0xff) as u8 as char;
                            if line != s.lineNo {
                                return err_tok(s, t, &format!("الاقواس الغالقة '{}' لم تطابق الاقواس البادئة '{}' في السطر {}", ch, op, line));
                            }
                            return err_tok(s, t, &format!("الاقواس الغالقة '{}' لم تطابق الاقواس البادئة '{}'", ch, op));
                        }
                    }
                    if mode_inside_fstring(s) {
                        let m = get_mode(s);
                        (*m).curlyBracDepth -= 1;
                        if (*m).curlyBracDepth < 0 { return err_tok(s, t, &format!("نص_منسق: عدم تطابق '{}'", (c & 0xff) as u8 as char)); }
                        if c == b'}' as i32 && (*m).curlyBracDepth == (*m).curlyBracExprStartDepth {
                            (*m).curlyBracExprStartDepth -= 1;
                            (*m).type_ = 1;
                            (*m).inFormatSpec = 0;
                            (*m).fStringDebug = 0;
                        }
                    }
                }
                _ => {}
            }
            if c == b'=' as i32 && mode_inside_fstring(s) && (*get_mode(s)).curlyBracExprStartDepth >= 0 {
                (*get_mode(s)).fStringDebug = 1;
            }
            pstart = s.start; pend = s.cur;
            let mut ch = c;
            if is_2byte(ch) { ch = tok_next_char(s); }
            return setup_token(s, t, one_char(ch), pstart, pend);
        }
    }
}

unsafe fn letter_quote(s: &mut TokenState, t: &mut AlifToken, quote: i32, _p0: *const u8) -> i32 {
    let mut quote_size = 1;
    let mut end_quote_size = 0;
    s.firstLineNo = s.lineNo;
    s.multiLineStart = s.lineStart;
    let mut c = tok_next_char(s);
    if c == quote {
        c = tok_next_char(s);
        if c == quote { quote_size = 3; } else { end_quote_size = 1; }
    }
    if c != quote { tok_backup(s, c); }
    while end_quote_size != quote_size {
        c = tok_next_char(s);
        if c == EOF || (quote_size == 1 && c == b'\n' as i32) {
            return err_tok(s, t, &format!("نص لم يتم إنهاؤه في السطر {}", s.lineNo));
        }
        if c == quote { end_quote_size += 1; } else { end_quote_size = 0; }
        if c == b'\\' as i32 {
            c = tok_next_char(s);
            if c == b'\r' as i32 { c = tok_next_char(s); }
        }
    }
    let pstart = s.start; let pend = s.cur;
    setup_token(s, t, STRING, pstart, pend)
}

unsafe fn number_fraction(s: &mut TokenState, t: &mut AlifToken, _p0: *const u8) -> i32 {
    let mut c;
    loop {
        loop { c = tok_next_char(s); if !is_digit(c) { break; } }
        if c != b'_' as i32 { break; }
        c = tok_next_char(s);
        if !is_digit(c) { tok_backup(s, c); return syntax_error(s, "رقم عشري غير صحيح"); }
    }
    // The C++ accepts no Latin exponent: 'e' after a number is an identifier
    // character, so `1e10` is "تركيب عشري غير صحيح" there. The port stops where
    // the reference stops. See عيوب-الـ-C++-الأصلية.md, entry ١٥.
    if verify_end_of_number(s, c, "عشري") == 0 { return setup_token(s, t, ERRORTOKEN, null(), null()); }
    tok_backup(s, c);
    let pstart = s.start; let pend = s.cur;
    setup_token(s, t, NUMBER, pstart, pend)
}

unsafe fn number_token(s: &mut TokenState, t: &mut AlifToken, c0: i32, _p0: *const u8) -> i32 {
    let mut base: i32 = 0;
    if c0 == b'0' as i32 {
        let save_cur = s.cur;
        let save_col = s.colOffset;
        let c1 = tok_next_char(s);
        if is_2byte(c1) {
            let c2 = tok_next_char(s);
            base = if c2 == 179 { b'x' as i32 } else if c2 == 133 { b'o' as i32 } else if c2 == 171 { b'b' as i32 } else { 0 };
            if base == 0 { s.cur = save_cur; s.colOffset = save_col; }
        } else if c1 == b'x' as i32 || c1 == b'X' as i32 { base = b'x' as i32; }
        else if c1 == b'o' as i32 || c1 == b'O' as i32 { base = b'o' as i32; }
        else if c1 == b'b' as i32 || c1 == b'B' as i32 { base = b'b' as i32; }
        else {
            // صفر بادئ في عدد عشري. ++C يستهلك الأصفار، وإن جاء بعدها رقم غير صفر
            // تراجع فانتهى الرمز عند الأصفار، لأن رسالة «لا يُسمح بالأصفار البادئة»
            // معلَّقة هناك (defects/d18). فيصير ما بعد الأصفار رمزًا ثانيًا ويخطئ
            // المحلّل خطأ نسق. المنقول هنا نفس المسار، والرسالة المعلَّقة تبقى معلَّقة.
            s.cur = save_cur;
            s.colOffset = save_col;
            let mut c = tok_next_char(s);
            loop {
                if c == b'_' as i32 {
                    c = tok_next_char(s);
                    if !is_digit(c) {
                        tok_backup(s, c);
                        return err_tok(s, t, "رقم ثنائي غير صحيح");
                    }
                }
                if c != b'0' as i32 {
                    break;
                }
                c = tok_next_char(s);
            }
            // ++C يستهلك بقية الأرقام ثم يتراجع خطوة واحدة، فالرمز يحمل كل
            // الأرقام إلا الأخير، والذي بعده يصير رمزًا ثانيًا. التراجع عند أول
            // رقم يعطي العمود الأول لا الأخير حين يتبع الأصفار رقمان.
            if is_digit(c) {
                c = tok_decimal_tail(s);
                if c == 0 {
                    return setup_token(s, t, ERRORTOKEN, null(), null());
                }
                if s.tokExtraTokens == 0 {
                    // تراجعان: الأول يردّ المؤشر على المحرف الفاصل (tok_decimal_tail
                    // يتجاوزه)، والثاني على آخر رقم، فيصير الرمز كل الأرقام إلا الأخير.
                    tok_backup(s, c);
                    tok_backup(s, c);
                }
                let pstart = s.start;
                let pend = s.cur;
                return setup_token(s, t, NUMBER, pstart, pend);
            }
            s.cur = save_cur;
            s.colOffset = save_col;
        }
        if base != 0 {
            let mut c = tok_next_char(s);
            if base == b'x' as i32 {
                loop {
                    if is_2byte(c) { c = tok_next_char(s); }
                    if c == b'_' as i32 { c = tok_next_char(s); }
                    if !is_xdigit(c) { tok_backup(s, c); return err_tok(s, t, "رقم ستعشري غير صحيح"); }
                    loop {
                        c = tok_next_char(s);
                        if is_2byte(c) {
                            let q = tok_next_char(s);
                            if q == EOF { break; }
                            continue;
                        }
                        if !is_xdigit(c) { break; }
                    }
                    if c != b'_' as i32 { break; }
                }
            } else if base == b'o' as i32 {
                loop {
                    if c == b'_' as i32 { c = tok_next_char(s); }
                    if c < b'0' as i32 || c >= b'8' as i32 {
                        if is_digit(c) { return err_tok(s, t, &format!("رقم ثماني غير صحيح '{}'", c)); }
                        tok_backup(s, c);
                        return err_tok(s, t, "رقم ثماني غير صحيح");
                    }
                    loop { c = tok_next_char(s); if !(c >= b'0' as i32 && c < b'8' as i32) { break; } }
                    if c != b'-' as i32 { break; }
                }
                if is_digit(c) { return err_tok(s, t, &format!("رقم ثماني غير صحيح '{}'", c)); }
            } else {
                loop {
                    if c == b'_' as i32 { c = tok_next_char(s); }
                    if c != b'0' as i32 && c != b'1' as i32 {
                        if is_digit(c) { return err_tok(s, t, &format!("رقم ثنائي غير صحيح '{}'", c)); }
                        tok_next_char(s);
                        return err_tok(s, t, "رقم ثنائي غير صحيح");
                    }
                    loop { c = tok_next_char(s); if !(c == b'0' as i32 || c == b'1' as i32) { break; } }
                    if c != b'_' as i32 { break; }
                }
                if is_digit(c) { return err_tok(s, t, &format!("رقم ثنائي غير صحيح '{}'", c)); }
            }
            let kind = if base == b'x' as i32 { "ستعشري" } else if base == b'o' as i32 { "ثماني" } else { "ثنائي" };
            if verify_end_of_number(s, c, kind) == 0 { return setup_token(s, t, ERRORTOKEN, null(), null()); }
            tok_backup(s, c);
            let pstart = s.start; let pend = s.cur;
            return setup_token(s, t, NUMBER, pstart, pend);
        }
    }
    // integer part
    loop {
        let c = tok_next_char(s);
        if is_digit(c) || c == b'_' as i32 { continue; }
        tok_backup(s, c);
        break;
    }
    // fraction
    let c = tok_next_char(s);
    if c == b'.' as i32 {
        let nc = tok_next_char(s);
        if is_digit(nc) {
            loop {
                let d = tok_next_char(s);
                if is_digit(d) || d == b'_' as i32 { continue; }
                tok_backup(s, d);
                break;
            }
        } else {
            // `5.` is a float in the C++ tokenizer whatever follows it: it prints
            // 5.0 before `)`, before a space, before `+`, and at end of input.
            // The reference never takes the dot back out of the number; it leaves
            // the dot in and lets verify_end_of_number below reject only an ASCII
            // identifier character (`5.abc`, `5._x` -> "تركيب عشري غير صحيح").
            // Taking the dot out here made `5.` a number followed by a bare dot
            // token, and the parser reported a syntax error instead (2026-12-29).
            tok_backup(s, nc);
        }
    } else {
        tok_backup(s, c);
    }
    // No exponent form, same reason as number_fraction above.
    let c = tok_next_char(s);
    if verify_end_of_number(s, c, "عشري") == 0 {
        return setup_token(s, t, ERRORTOKEN, null(), null());
    }
    tok_backup(s, c);
    let pstart = s.start; let pend = s.cur;
    setup_token(s, t, NUMBER, pstart, pend)
}

unsafe fn fstring_quote(s: &mut TokenState, t: &mut AlifToken, quote: i32) -> i32 {
    let mut quote_size = 1;
    s.firstLineNo = s.lineNo;
    s.multiLineStart = s.lineStart;
    let after = tok_next_char(s);
    if after == quote {
        let after2 = tok_next_char(s);
        if after2 == quote { quote_size = 3; }
        else { tok_backup(s, after2); tok_backup(s, after); }
    }
    if after != quote { tok_backup(s, after); }
    let pstart = s.start; let pend = s.cur;
    if s.tokModeStackIndex + 1 >= MAXFSTRING_LEVEL as i32 { return err_tok(s, t, "لقد تجاوزت الحد الاقصى للنص المنسق المتداخل"); }
    s.tokModeStackIndex += 1;
    let m = get_mode(s);
    (*m).type_ = 1;
    (*m).fStringQuote = quote as u8;
    (*m).fStringQuoteSize = quote_size;
    (*m).fStringStart = s.start;
    (*m).fStringMultiLineStart = s.lineStart;
    (*m).fStringLineStart = s.lineNo;
    (*m).fStringStartOffset = -1;
    (*m).fStringMultiLineStartOffset = -1;
    (*m).lastExprBuff = null_mut();
    (*m).lastExprSize = 0;
    (*m).lastExprEnd = -1;
    (*m).inFormatSpec = 0;
    (*m).fStringDebug = 0;
    let sb = s.start;
    let first = *sb;
    let second = *sb.add(1);
    let third = *sb.add(2);
    if first == 0xD9 && second == 0x85 { (*m).fStringRaw = if third == 0xD8 { 1 } else { 0 }; }
    else if first == 0xD8 && second == 0xAE { (*m).fStringRaw = 1; }
    (*m).curlyBracDepth = 0;
    (*m).curlyBracExprStartDepth = -1;
    setup_token(s, t, FSTRINGSTART, pstart, pend)
}

unsafe fn fstring_get(s: &mut TokenState, t: &mut AlifToken) -> i32 {
    s.start = s.cur;
    s.firstLineNo = s.lineNo;
    s.startingColOffset = s.colOffset;
    let quote = (*get_mode(s)).fStringQuote as i32;
    let qsize = (*get_mode(s)).fStringQuoteSize;
    let start_char = tok_next_char(s);
    if start_char == b'{' as i32 {
        let peek1 = tok_next_char(s);
        tok_backup(s, peek1);
        tok_backup(s, start_char);
        if peek1 != b'{' as i32 {
            (*get_mode(s)).curlyBracExprStartDepth += 1;
            if (*get_mode(s)).curlyBracExprStartDepth >= MAX_EXPR_NESTING { return err_tok(s, t, "نص منسق:التعبير المتداخل للنص المنسق وصل الحد الاقصى لعدد التداخلات"); }
            (*get_mode(s)).type_ = 0;
            return normal_get(s, t);
        }
    } else {
        tok_backup(s, start_char);
    }
    let mut all_q = true;
    for _ in 0..qsize {
        let q = tok_next_char(s);
        if q != quote { tok_backup(s, q); all_q = false; break; }
    }
    if all_q {
        if !(*get_mode(s)).lastExprBuff.is_null() {
            (*get_mode(s)).lastExprBuff = null_mut();
            (*get_mode(s)).lastExprSize = 0;
            (*get_mode(s)).lastExprEnd = -1;
        }
        let pstart = s.start; let pend = s.cur;
        s.tokModeStackIndex -= 1;
        return setup_token(s, t, FSTRINGEND, pstart, pend);
    }
    s.multiLineStart = s.lineStart;
    let mut end_quote_size = 0i32;
    let mut unicode_escape = 0;
    while end_quote_size != qsize {
        let c = tok_next_char(s);
        let in_format = (*get_mode(s)).inFormatSpec != 0 && (*get_mode(s)).curlyBracExprStartDepth >= 0;
        if c == EOF || (qsize == 1 && c == b'\n' as i32) {
            if in_format && c == b'\n' as i32 {
                tok_backup(s, c);
                (*get_mode(s)).type_ = 0;
                (*get_mode(s)).inFormatSpec = 0;
                let pstart = s.start; let pend = s.cur;
                return setup_token(s, t, FSTRINGMIDDLE, pstart, pend);
            }
            if qsize == 3 {
                return err_tok(s, t, &format!("نص متعدد الاسطر غير منتهي (السطر {})", s.lineNo));
            }
            return err_tok(s, t, &format!("نص منسق غير منتهي السطر {})", s.lineNo));
        }
        if c == quote { end_quote_size += 1; continue; } else { end_quote_size = 0; }
        if c == b'{' as i32 {
            let peek = tok_next_char(s);
            if peek != b'{' as i32 || in_format {
                tok_backup(s, peek); tok_backup(s, c);
                (*get_mode(s)).curlyBracExprStartDepth += 1;
                if (*get_mode(s)).curlyBracExprStartDepth >= MAX_EXPR_NESTING { return err_tok(s, t, "نص منسق:التعبير المتداخل للنص المنسق وصل الحد الاقصى لعدد التداخلات"); }
                (*get_mode(s)).type_ = 0;
                (*get_mode(s)).inFormatSpec = 0;
                let pstart = s.start; let pend = s.cur;
                return setup_token(s, t, FSTRINGMIDDLE, pstart, pend);
            } else {
                let pstart = s.start; let pend = s.cur.sub(1);
                return setup_token(s, t, FSTRINGMIDDLE, pstart, pend);
            }
        } else if c == b'}' as i32 {
            if unicode_escape != 0 {
                let pstart = s.start; let pend = s.cur;
                return setup_token(s, t, FSTRINGMIDDLE, pstart, pend);
            }
            let peek = tok_next_char(s);
            let cursor = (*get_mode(s)).curlyBracDepth;
            if peek == b'}' as i32 && !in_format && cursor == 0 {
                let pstart = s.start; let pend = s.cur.sub(1);
                return setup_token(s, t, FSTRINGMIDDLE, pstart, pend);
            } else {
                tok_backup(s, peek); tok_backup(s, c);
                (*get_mode(s)).type_ = 0;
                (*get_mode(s)).inFormatSpec = 0;
                let pstart = s.start; let pend = s.cur;
                return setup_token(s, t, FSTRINGMIDDLE, pstart, pend);
            }
        } else if c == b'\\' as i32 {
            let mut peek = tok_next_char(s);
            if peek == b'\r' as i32 { peek = tok_next_char(s); }
            if peek == b'{' as i32 || peek == b'}' as i32 { tok_backup(s, peek); continue; }
            if (*get_mode(s)).fStringRaw == 0 && peek == b'N' as i32 {
                let p2 = tok_next_char(s);
                if p2 == b'{' as i32 { unicode_escape = 1; } else { tok_backup(s, p2); }
            }
        }
    }
    for _ in 0..qsize { tok_backup(s, quote); }
    let pstart = s.start; let pend = s.cur;
    setup_token(s, t, FSTRINGMIDDLE, pstart, pend)
}

#[no_mangle]
pub unsafe extern "C" fn alifTokenizer_get(s: *mut TokenState, t: *mut AlifToken) -> i32 {
    alifRustTokenizer_get(s, t)
}

#[no_mangle]
pub unsafe extern "C" fn alifRustTokenizer_get(s: *mut TokenState, t: *mut AlifToken) -> i32 {
    let st = &mut *s;
    let tk = &mut *t;
    let result = if st.tokModeStackIndex > 0 && (*get_mode(st)).type_ != 0 {
        fstring_get(st, tk)
    } else {
        normal_get(st, tk)
    };
    if st.decodingErred != 0 { return ERRORTOKEN; }
    result
}
