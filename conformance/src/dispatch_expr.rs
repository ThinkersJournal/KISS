// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reference recursive-descent evaluator for the KISS-Contract §6.6-0006 Dispatch
//! **expression grammar**: arithmetic over launch-scalar symbols, `ceil_div`, and
//! the element-subscript operator `sym[k]` (the R1.1 grammar fix, issue #43).
//!
//! Grammar (exactly as pinned by §6.6-0006):
//! ```text
//! expr   := term (('+' | '-') term)*
//! term   := factor (('*' | '/') factor)*
//! factor := int | 'ceil_div' '(' expr ',' expr ')' | symbol ('[' int ']')? | '(' expr ')'
//! ```
//! Left-associative; the subscript binds tighter than `* /`, which bind tighter
//! than `+ -`.
//!
//! The launch-scalar symbol vocabulary of a contract (§6.5-0004a: the symbols its own Interface declares) splits into:
//!   * **array** symbols (`array_len_kind = rank`, §6.11-0006): `extents{i}`,
//!     `strides{i}`, `idx_extents{i}` — spelled with the operand index appended
//!     (`extents0`, `strides0`, `idx_extents0`, …) — REQUIRE a `[k]` subscript.
//!   * **scalar** symbols: `n`, `ws_bytes` (no operand index) and `off{i}`,
//!     `param{i}` (an appended operand/param index, but no `[k]` subscript).
//!
//! A Domain-mode field (`invocation_domain` / `workgroup_sizing` / `count_to_grid`)
//! MUST evaluate to a non-negative integer; Structural mode (used by the
//! bind and layout evaluators, where class-2 strides may be negative) is exempt. Any malformed or out-of-vocabulary expression is a typed
//! [`Decline`], never a panic (KISS-Conform §6.7).

// ---- launch scalars (Contract §6.5-0004a) -------------------------------------

/// The concrete launch-scalar values a Dispatch expression is evaluated against.
#[derive(Debug, Clone)]
pub struct LaunchScalars {
    /// The Interface `rank` — the axis count for every `extents{i}`/`strides{i}`.
    pub rank: u32,
    /// The element count `n`.
    pub n: i64,
    /// `extents[operand][axis]`.
    pub extents: Vec<Vec<i64>>,
    /// `strides[operand][axis]` (may be negative — class-2 signed strides).
    pub strides: Vec<Vec<i64>>,
    /// `idx_extents[index-operand][axis]`; its own rank is that index operand's
    /// rank, which may differ from `rank`.
    pub idx_extents: Vec<Vec<i64>>,
    /// `off[operand]` — a scalar base offset per operand (class-4).
    pub off: Vec<i64>,
    /// The shared-memory/workspace byte count.
    /// `None` = the Interface declares no workspace (classes 6/7 absent), so `ws_bytes` is outside
    /// this contract's vocabulary and declines `UnknownSymbol` (§6.5-0004a).
    pub ws_bytes: Option<i64>,
    /// `param[field]` — declared op params.
    pub param: Vec<i64>,
}

/// Whether the §6.6-0006 non-negative post-condition applies: Domain fields
/// (`invocation_domain` / `workgroup_sizing` / `count_to_grid`) enforce it;
/// Structural evaluations (bind and layout, where strides may be negative) do not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvalMode {
    Domain,
    Structural,
}

/// A typed decline: an evaluator MUST refuse a malformed or out-of-vocabulary
/// expression with one of these, never a panic (KISS-Conform §6.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decline {
    /// An identifier that names no symbol in this contract's launch-scalar symbol vocabulary.
    UnknownSymbol(String),
    /// A `[k]` subscript applied to a scalar symbol (`n`, `off{i}`, `ws_bytes`,
    /// `param{i}`).
    SubscriptOfScalar(String),
    /// A rank-length array symbol (`extents{i}`/`strides{i}`/`idx_extents{i}`)
    /// used with no `[k]` subscript.
    BareArraySymbol(String),
    /// `sym[k]` with `k >= rank` for that symbol's operand.
    SubscriptOutOfBounds { sym: String, k: u32, rank: u32 },
    /// Malformed input: an unexpected character, unexpected token,
    /// unparseable arithmetic (e.g. a zero/non-positive divisor), or an `i64`
    /// overflow in `+ - * /` / `ceil_div`.
    ParseError(String),
    /// A Domain-mode expression (or one of its sub-expressions) evaluated
    /// negative.
    NegativeInDomain(i64),
    /// A `/` whose divisor is zero (§6.6-0009(c)). `bound` is true when the divisor expression names a
    /// launch-scalar symbol (its value comes from the bound environment: a bind-time decline, §6.12-0007);
    /// false when it is constant text (`n / 0`: a build-time fault).
    DivisionByZero { bound: bool },
    /// A `ceil_div` whose divisor is zero or negative (§6.6-0009(b)); `bound` as for [`Decline::DivisionByZero`]
    /// (§6.12-0008).
    CeilDivDivisor { bound: bool, value: i64 },
    /// A `+ - *` or `ceil_div` step (or the one unrepresentable quotient, `i64::MIN / -1`,
    /// §6.6-0009(d)) left the signed 64-bit range. Never wrapped or saturated (§6.12-0005). `bound` is
    /// true when the step's operands name a launch-scalar symbol (its value comes from the bound
    /// environment: a bind-time `affine_overflow`); false when both operands are constant text
    /// (`i64::MIN / -1`, `9223372036854775807 + 1`): a build-time fault, as a constant zero divisor
    /// is (CireSnave 2026-12-17, board 677 item 886 "a").
    Overflow { bound: bool },
}

// ---- lexer ---------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    Int(i64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    End,
}

/// Tokenize a Dispatch expression: integer literals, `[a-z][a-z0-9_]*`
/// identifiers (greedily capturing a trailing operand-index digit run as part
/// of the symbol spelling), the operators `+ - * /`, `( ) [ ] ,`. Any other
/// character is a typed decline, never a panic.
fn lex(src: &str) -> Result<Vec<Tok>, Decline> {
    let mut toks = Vec::new();
    let b = src.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let c = b[i] as char;
        // §6.6-0006 as amended (CireSnave 2026-12-17, board 677 item 892, whitespace "a"): an expression
        // carries NO whitespace. `n+1` and `n + 1` were two spellings of one expression while the
        // document's bytes are exact (§6.6-0009), so the second is a typed decline.
        if c.is_ascii_whitespace() {
            return Err(Decline::ParseError(format!("whitespace `{}` is not permitted in an expression", c.escape_default())));
        }
        match c {
            '+' => {
                toks.push(Tok::Plus);
                i += 1;
            }
            '-' => {
                toks.push(Tok::Minus);
                i += 1;
            }
            '*' => {
                toks.push(Tok::Star);
                i += 1;
            }
            '/' => {
                toks.push(Tok::Slash);
                i += 1;
            }
            '(' => {
                toks.push(Tok::LParen);
                i += 1;
            }
            ')' => {
                toks.push(Tok::RParen);
                i += 1;
            }
            '[' => {
                toks.push(Tok::LBracket);
                i += 1;
            }
            ']' => {
                toks.push(Tok::RBracket);
                i += 1;
            }
            ',' => {
                toks.push(Tok::Comma);
                i += 1;
            }
            '0'..='9' => {
                let start = i;
                while i < b.len() && (b[i] as char).is_ascii_digit() {
                    i += 1;
                }
                let s = &src[start..i];
                // A literal is a canonical decimal (§6.11-0001): `007` and `[00]` decline, as every other
                // decimal in a contract document does (board 677 item 892, leading zeros).
                if s.len() > 1 && s.starts_with('0') {
                    return Err(Decline::ParseError(format!("integer literal `{s}` has a leading zero")));
                }
                let v: i64 = s
                    .parse()
                    .map_err(|_| Decline::ParseError(format!("bad integer literal `{s}`")))?;
                toks.push(Tok::Int(v));
            }
            'a'..='z' => {
                let start = i;
                while i < b.len() && {
                    let ch = b[i] as char;
                    ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_'
                } {
                    i += 1;
                }
                toks.push(Tok::Ident(src[start..i].to_string()));
            }
            other => {
                return Err(Decline::ParseError(format!("unexpected character `{other}`")));
            }
        }
    }
    toks.push(Tok::End);
    Ok(toks)
}

// ---- AST -------------------------------------------------------------------

#[derive(Debug, Clone)]
enum Ast {
    Int(i64),
    /// A scalar symbol reference (no subscript in source).
    Symbol(String),
    /// A `sym[k]` element-subscript reference. `k` is kept as the raw `i64`
    /// the lexer produced (not yet narrowed to `u32`) because the parser has
    /// no `rank` to bounds-check against — narrowing happens at resolution
    /// time, once `rank` is known, so an oversized literal (`> u32::MAX`)
    /// can't wrap into a spuriously in-range axis.
    Subscript(String, i64),
    Add(Box<Ast>, Box<Ast>),
    Sub(Box<Ast>, Box<Ast>),
    Mul(Box<Ast>, Box<Ast>),
    Div(Box<Ast>, Box<Ast>),
    CeilDiv(Box<Ast>, Box<Ast>),
}

// ---- parser (exactly: expr := term (('+'|'-') term)*;
//              term := factor (('*'|'/') factor)*;
//              factor := int | ceil_div(expr,expr) | symbol ('[' int ']')? | '(' expr ')') ----

struct Parser<'a> {
    toks: &'a [Tok],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &Tok {
        &self.toks[self.pos]
    }

    fn bump(&mut self) -> Tok {
        let t = self.toks[self.pos].clone();
        if self.toks[self.pos] != Tok::End {
            self.pos += 1;
        }
        t
    }

    fn expect(&mut self, want: &Tok) -> Result<(), Decline> {
        if self.peek() == want {
            self.bump();
            Ok(())
        } else {
            Err(Decline::ParseError(format!(
                "expected {want:?}, found {:?}",
                self.peek()
            )))
        }
    }

    fn parse_expr(&mut self) -> Result<Ast, Decline> {
        let mut lhs = self.parse_term()?;
        loop {
            match self.peek() {
                Tok::Plus => {
                    self.bump();
                    let rhs = self.parse_term()?;
                    lhs = Ast::Add(Box::new(lhs), Box::new(rhs));
                }
                Tok::Minus => {
                    self.bump();
                    let rhs = self.parse_term()?;
                    lhs = Ast::Sub(Box::new(lhs), Box::new(rhs));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_term(&mut self) -> Result<Ast, Decline> {
        let mut lhs = self.parse_factor()?;
        loop {
            match self.peek() {
                Tok::Star => {
                    self.bump();
                    let rhs = self.parse_factor()?;
                    lhs = Ast::Mul(Box::new(lhs), Box::new(rhs));
                }
                Tok::Slash => {
                    self.bump();
                    let rhs = self.parse_factor()?;
                    lhs = Ast::Div(Box::new(lhs), Box::new(rhs));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_factor(&mut self) -> Result<Ast, Decline> {
        match self.peek().clone() {
            Tok::Int(v) => {
                self.bump();
                Ok(Ast::Int(v))
            }
            Tok::LParen => {
                self.bump();
                let e = self.parse_expr()?;
                self.expect(&Tok::RParen)?;
                Ok(e)
            }
            Tok::Ident(name) => {
                self.bump();
                if name == "ceil_div" {
                    self.expect(&Tok::LParen)?;
                    let a = self.parse_expr()?;
                    self.expect(&Tok::Comma)?;
                    let b = self.parse_expr()?;
                    self.expect(&Tok::RParen)?;
                    Ok(Ast::CeilDiv(Box::new(a), Box::new(b)))
                } else if matches!(self.peek(), Tok::LBracket) {
                    self.bump();
                    // Kept as `i64` here (not narrowed to `u32`) — see the
                    // `Ast::Subscript` doc comment: bounds-checking against
                    // `rank` happens at resolution time, not here.
                    let k = match self.peek().clone() {
                        Tok::Int(v) if v >= 0 => {
                            self.bump();
                            v
                        }
                        other => {
                            return Err(Decline::ParseError(format!(
                                "expected a non-negative integer subscript after `{name}[`, found {other:?}"
                            )));
                        }
                    };
                    self.expect(&Tok::RBracket)?;
                    Ok(Ast::Subscript(name, k))
                } else {
                    Ok(Ast::Symbol(name))
                }
            }
            other => Err(Decline::ParseError(format!("unexpected token {other:?}"))),
        }
    }
}

// ---- symbol resolution -------------------------------------------------------

/// Split a symbol spelling into its base name and trailing operand-index digit
/// run, e.g. `"extents0"` -> `("extents", Some(0))`, `"n"` -> `("n", None)`.
fn split_ident(name: &str) -> (&str, Option<u32>) {
    let digit_start = name
        .rfind(|c: char| !c.is_ascii_digit())
        .map(|i| i + 1)
        .unwrap_or(0);
    if digit_start < name.len() {
        (&name[..digit_start], name[digit_start..].parse().ok())
    } else {
        (name, None)
    }
}

/// Resolve a bare (non-subscripted) scalar symbol reference.
fn resolve_scalar(name: &str, s: &LaunchScalars) -> Result<i64, Decline> {
    let (base, idx) = split_ident(name);
    match (base, idx) {
        ("n", None) => Ok(s.n),
        ("ws_bytes", None) => s
            .ws_bytes
            .ok_or_else(|| Decline::UnknownSymbol(name.to_string())),
        ("off", Some(i)) => s
            .off
            .get(i as usize)
            .copied()
            .ok_or_else(|| Decline::UnknownSymbol(name.to_string())),
        ("param", Some(i)) => s
            .param
            .get(i as usize)
            .copied()
            .ok_or_else(|| Decline::UnknownSymbol(name.to_string())),
        ("extents", Some(_)) | ("strides", Some(_)) | ("idx_extents", Some(_)) => {
            Err(Decline::BareArraySymbol(name.to_string()))
        }
        _ => Err(Decline::UnknownSymbol(name.to_string())),
    }
}

/// Resolve one array row (`extents[i]` or `strides[i]`) against the shared
/// Interface `rank`, then subscript it at axis `k`.
///
/// `k` is compared against `rank` as `i64` **before** any narrowing to `u32`,
/// so an oversized subscript literal (larger than `u32::MAX`) can never wrap
/// around into a spuriously in-range axis — it always declines out-of-bounds.
fn resolve_rank_array(
    name: &str,
    rows: &[Vec<i64>],
    i: u32,
    k: i64,
    rank: u32,
) -> Result<i64, Decline> {
    let row = rows
        .get(i as usize)
        .ok_or_else(|| Decline::UnknownSymbol(name.to_string()))?;
    if k >= rank as i64 {
        // The decline just needs to REPORT an out-of-bounds `k`; the exact
        // (possibly huge) literal value need not round-trip through `u32`.
        let k_reported = k.min(u32::MAX as i64) as u32;
        return Err(Decline::SubscriptOutOfBounds { sym: name.to_string(), k: k_reported, rank });
    }
    // k is now known to be in 0..rank and rank: u32, so this narrowing is exact.
    let k_u32 = k as u32;
    row.get(k_u32 as usize)
        .copied()
        .ok_or_else(|| Decline::SubscriptOutOfBounds { sym: name.to_string(), k: k_u32, rank })
}

/// Resolve a `sym[k]` element-subscript reference.
fn resolve_subscript(name: &str, k: i64, s: &LaunchScalars) -> Result<i64, Decline> {
    let (base, idx) = split_ident(name);
    match (base, idx) {
        ("n", None) | ("ws_bytes", None) | ("off", Some(_)) | ("param", Some(_)) => {
            Err(Decline::SubscriptOfScalar(name.to_string()))
        }
        ("extents", Some(i)) => resolve_rank_array(name, &s.extents, i, k, s.rank),
        ("strides", Some(i)) => resolve_rank_array(name, &s.strides, i, k, s.rank),
        ("idx_extents", Some(i)) => {
            let row = s
                .idx_extents
                .get(i as usize)
                .ok_or_else(|| Decline::UnknownSymbol(name.to_string()))?;
            let rank = row.len() as u32;
            if k >= rank as i64 {
                let k_reported = k.min(u32::MAX as i64) as u32;
                return Err(Decline::SubscriptOutOfBounds { sym: name.to_string(), k: k_reported, rank });
            }
            Ok(row[k as usize])
        }
        _ => Err(Decline::UnknownSymbol(name.to_string())),
    }
}

// ---- evaluation (§6.6-0006 non-negative Domain post-condition) ---------------

/// Ceiling division `ceil_div(a, b) = ceil(a / b)`, defined for a positive
/// divisor. A non-positive divisor is a decline (design choice: the grammar
/// gives no meaning to `ceil_div` by zero or a negative divisor, so it is
/// treated as malformed input rather than silently picking a rounding rule).
fn ceil_div(a: i64, b: i64, bound: bool, step_bound: bool) -> Result<i64, Decline> {
    if b <= 0 {
        return Err(Decline::CeilDivDivisor { bound, value: b });
    }
    // `a + b - 1` in checked arithmetic: this module never panics, including
    // on the near-i64::MAX inputs a Dispatch expression's launch scalars can
    // legitimately carry.
    let numerator = a
        .checked_add(b)
        .and_then(|x| x.checked_sub(1))
        .ok_or(Decline::Overflow { bound: step_bound })?;
    Ok(numerator.div_euclid(b))
}

/// Whether an expression names any launch-scalar symbol (so its value can come from the bound environment).
fn names_symbol(node: &Ast) -> bool {
    match node {
        Ast::Int(_) => false,
        Ast::Symbol(_) | Ast::Subscript(..) => true,
        Ast::Add(a, b) | Ast::Sub(a, b) | Ast::Mul(a, b) | Ast::Div(a, b) | Ast::CeilDiv(a, b) => names_symbol(a) || names_symbol(b),
    }
}

fn eval_ast(node: &Ast, s: &LaunchScalars, mode: EvalMode) -> Result<i64, Decline> {
    let v = match node {
        Ast::Int(v) => *v,
        Ast::Symbol(name) => resolve_scalar(name, s)?,
        Ast::Subscript(name, k) => resolve_subscript(name, *k, s)?,
        // `+ - *` use checked arithmetic — a bare `i64` op panics on overflow
        // (aborting the process) in a debug/conformance build, which would
        // break this module's "never a panic" contract (KISS-Conform §6.7).
        Ast::Add(a, b) => {
            let (av, bv) = (eval_ast(a, s, mode)?, eval_ast(b, s, mode)?);
            av.checked_add(bv)
                .ok_or(Decline::Overflow { bound: names_symbol(node) })?
        }
        Ast::Sub(a, b) => {
            let (av, bv) = (eval_ast(a, s, mode)?, eval_ast(b, s, mode)?);
            av.checked_sub(bv)
                .ok_or(Decline::Overflow { bound: names_symbol(node) })?
        }
        Ast::Mul(a, b) => {
            let (av, bv) = (eval_ast(a, s, mode)?, eval_ast(b, s, mode)?);
            av.checked_mul(bv)
                .ok_or(Decline::Overflow { bound: names_symbol(node) })?
        }
        Ast::Div(a, b) => {
            let (av, bv) = (eval_ast(a, s, mode)?, eval_ast(b, s, mode)?);
            // `/` truncates toward zero (Rust's native `i64` division) — the reference
            // evaluator's chosen rounding — §6.6-0006 does not pin `/` rounding (a
            // recorded residual) — distinct from `ceil_div`'s flooring `div_euclid`.
            // `checked_div` covers BOTH a zero divisor and the one other way integer
            // division can trap (`i64::MIN / -1`, which overflows the positive result).
            if bv == 0 {
                return Err(Decline::DivisionByZero { bound: names_symbol(b) });
            }
            av.checked_div(bv).ok_or(Decline::Overflow { bound: names_symbol(node) })?
        }
        Ast::CeilDiv(a, b) => {
            let (av, bv) = (eval_ast(a, s, mode)?, eval_ast(b, s, mode)?);
            ceil_div(av, bv, names_symbol(b), names_symbol(node))?
        }
    };
    if mode == EvalMode::Domain && v < 0 {
        return Err(Decline::NegativeInDomain(v));
    }
    Ok(v)
}

/// Evaluate a Dispatch §6.6-0006 expression against concrete launch-scalar
/// values. `mode` selects whether the non-negative post-condition applies
/// (Domain fields) or not (Structural fields, which may carry signed strides).
/// A malformed expression, an out-of-vocabulary symbol reference, or (in
/// Domain mode) a negative result is a typed [`Decline`] — this function never
/// panics on any `&str` input.
pub fn eval(expr: &str, s: &LaunchScalars, mode: EvalMode) -> Result<i64, Decline> {
    let toks = lex(expr)?;
    let mut p = Parser { toks: &toks, pos: 0 };
    let ast = p.parse_expr()?;
    if p.peek() != &Tok::End {
        return Err(Decline::ParseError(format!(
            "trailing input at token {:?}",
            p.peek()
        )));
    }
    eval_ast(&ast, s, mode)
}
