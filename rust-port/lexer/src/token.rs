// Token constants mirroring AlifCore_Token.h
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
pub const COMMENT: i32 = 57;
pub const FSTRINGSTART: i32 = 58;
pub const FSTRINGMIDDLE: i32 = 59;
pub const FSTRINGEND: i32 = 60;
pub const NL: i32 = 61;
pub const ERRORTOKEN: i32 = 62;

pub fn one_char(c: i32) -> i32 {
    match c {
        0x28 => LPAR, 0x29 => RPAR, 0x5b => LSQR, 0x5d => RSQR,
        0x2a => STAR, 0x2b => PLUS, 0x2d => MINUS, 0x2e => DOT,
        0x3a => COLON, 0x2c => COMMA, 0x3b => SEMI,
        140 => COMMA, // Arabic comma ، second byte 0x8C
        155 => SEMI,  // Arabic semicolon ؛ second byte 0x9B
        0x26 => AMPER, 0x3e => LESSTHAN, 0x3d => EQUAL, 0x3c => GREATERTHAN,
        0x21 => EXCLAMATION, 0x5c => SLASH, 0x5e => CIRCUMFLEX,
        0x7b => LBRACE, 0x7d => RBRACE, 0x7c => VBAR, 0x7e => TILDE, 0x40 => AT,
        _ => OP,
    }
}

pub fn two_chars(c1: i32, c2: i32) -> i32 {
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

pub fn three_chars(c1: i32, c2: i32, c3: i32) -> i32 {
    match c1 {
        0x5c => if c2 == 0x5c { if c3 == 0x3d { DOUBLESLASHEQUAL } else { OP } }
                 else if c2 == 0x2a { if c3 == 0x3d { SLASHSTAREQUAL } else { OP } } else { OP },
        0x3c => if c2 == 0x3c { if c3 == 0x3d { LSHIFTEQUAL } else { OP } } else { OP },
        0x3e => if c2 == 0x3e { if c3 == 0x3d { RSHIFTEQUAL } else { OP } } else { OP },
        0x2a => if c2 == 0x7c { if c3 == 0x3d { STARVBAREQUAL } else { OP } } else { OP },
        _ => OP,
    }
}

pub fn is_identifier_start(c: u8) -> bool {
    (161..=191).contains(&c) || (128..=138).contains(&c) || c == b'_'
}

pub fn is_identifier_char(c: u8) -> bool {
    is_identifier_start(c) || c.is_ascii_digit() || c.is_ascii_uppercase() || c.is_ascii_lowercase()
}

pub fn is_two_byte_identifier(c: u8) -> bool { c == 216 || c == 217 }
