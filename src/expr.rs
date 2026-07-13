#[derive(Debug, Clone, Copy, PartialEq)]
enum FuncKind {
    Sin,
    Cos,
    Tan,
    Sqrt,
    Log,
    Ln,
    Exp,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tok {
    Num(f64),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Const(f64),
    Func(FuncKind),
}

fn lex(s: &str) -> Option<Vec<Tok>> {
    let mut out = Vec::new();
    let bytes = s.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        match bytes[i] {
            b' ' | b'\t' | b'\n' | b'\r' => {
                i += 1;
            }
            b'^' => {
                out.push(Tok::Caret);
                i += 1;
            }
            b'+' => {
                out.push(Tok::Plus);
                i += 1;
            }
            b'-' => {
                out.push(Tok::Minus);
                i += 1;
            }
            b'*' => {
                out.push(Tok::Star);
                i += 1;
            }
            b'/' => {
                out.push(Tok::Slash);
                i += 1;
            }
            b'(' => {
                out.push(Tok::LParen);
                i += 1;
            }
            b')' => {
                out.push(Tok::RParen);
                i += 1;
            }
            b'0'..=b'9' => {
                let start = i;
                let mut saw_dot = false;

                while i < bytes.len() {
                    match bytes[i] {
                        b'0'..=b'9' => i += 1,
                        b'.' if !saw_dot => {
                            saw_dot = true;
                            i += 1;
                        }
                        _ => break,
                    }
                }

                let v: f64 = s[start..i].parse().ok()?;
                if !v.is_finite() {
                    return None;
                }

                out.push(Tok::Num(v));
            }
            b'a'..=b'z' | b'A'..=b'Z' => {
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
                    i += 1;
                }

                let name = &s[start..i];

                match name.to_ascii_lowercase().as_str() {
                    "pi" => out.push(Tok::Const(std::f64::consts::PI)),
                    "e" => out.push(Tok::Const(std::f64::consts::E)),
                    "sin" => out.push(Tok::Func(FuncKind::Sin)),
                    "cos" => out.push(Tok::Func(FuncKind::Cos)),
                    "tan" => out.push(Tok::Func(FuncKind::Tan)),
                    "sqrt" => out.push(Tok::Func(FuncKind::Sqrt)),
                    "log" => out.push(Tok::Func(FuncKind::Log)),
                    "ln" => out.push(Tok::Func(FuncKind::Ln)),
                    "exp" => out.push(Tok::Func(FuncKind::Exp)),
                    _ => return None,
                }
            }
            _ => {
                return None;
            }
        }
    }

    Some(out)
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Parser<'a> {
    toks: &'a [Tok],
    pos: usize,
    bin_ops: usize,
    only_op: Option<Tok>,
    has_func: bool,
    has_const: bool,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<Tok> {
        self.toks.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.peek()?;
        self.pos += 1;

        Some(t)
    }

    fn note_binop(&mut self, t: Tok) {
        self.bin_ops += 1;
        self.only_op = match self.only_op {
            None => Some(t),
            Some(prev) if prev == t => Some(t),
            Some(_) => None,
        };
    }

    fn expr(&mut self) -> Option<f64> {
        let mut acc = self.term()?;

        loop {
            match self.peek() {
                Some(Tok::Plus) => {
                    self.next();
                    self.note_binop(Tok::Plus);
                    acc += self.term()?;
                }
                Some(Tok::Minus) => {
                    self.next();
                    self.note_binop(Tok::Minus);
                    acc -= self.term()?;
                }
                _ => break,
            }
        }

        Some(acc)
    }

    fn term(&mut self) -> Option<f64> {
        let mut acc = self.unary()?;

        loop {
            match self.peek() {
                Some(Tok::Star) => {
                    self.next();
                    self.note_binop(Tok::Star);
                    acc *= self.unary()?;
                }
                Some(Tok::Slash) => {
                    self.next();
                    self.note_binop(Tok::Slash);
                    let d = self.unary()?;

                    if d == 0.0 {
                        return None;
                    }

                    acc /= d;
                }
                Some(t) if is_implicit_starter(t) => {
                    self.note_binop(Tok::Star);

                    acc *= self.unary()?;
                }
                _ => break,
            }
        }

        Some(acc)
    }

    fn unary(&mut self) -> Option<f64> {
        match self.peek()? {
            Tok::Plus => {
                self.next();
                self.unary()
            }
            Tok::Minus => {
                self.next();
                Some(-self.unary()?)
            }
            _ => self.power(),
        }
    }

    fn power(&mut self) -> Option<f64> {
        let base = self.primary()?;

        if matches!(self.peek(), Some(Tok::Caret)) {
            self.next();
            self.note_binop(Tok::Caret);
            let exp = self.unary()?;
            apply_pow(base, exp)
        } else {
            Some(base)
        }
    }

    fn primary(&mut self) -> Option<f64> {
        match self.next()? {
            Tok::Num(n) => Some(n),
            Tok::LParen => {
                let v = self.expr()?;
                (self.next()? == Tok::RParen).then_some(v)
            }
            Tok::Const(c) => {
                self.has_const = true;

                Some(c)
            }
            Tok::Func(f) => {
                self.has_func = true;
                (self.next()? == Tok::LParen).then_some(())?;
                let v = self.expr()?;
                (self.next()? == Tok::RParen).then_some(())?;

                apply_func(f, v)
            }
            _ => None,
        }
    }
}

fn apply_func(f: FuncKind, v: f64) -> Option<f64> {
    let r = match f {
        FuncKind::Sin => v.sin(),
        FuncKind::Cos => v.cos(),
        FuncKind::Tan => v.tan(),
        FuncKind::Sqrt if v >= 0.0 => v.sqrt(),
        FuncKind::Log if v > 0.0 => v.log10(),
        FuncKind::Ln if v > 0.0 => v.ln(),
        FuncKind::Exp => v.exp(),
        _ => return None,
    };

    r.is_finite().then_some(r)
}

fn apply_pow(base: f64, exp: f64) -> Option<f64> {
    if base == 0.0 && exp < 0.0 {
        return None;
    }

    let r = base.powf(exp);
    r.is_finite().then_some(r)
}

fn is_implicit_starter(t: Tok) -> bool {
    matches!(t, Tok::Const(_) | Tok::Func(_) | Tok::LParen)
}

fn label_of(bin_ops: usize, only_op: Option<Tok>, has_func: bool) -> &'static str {
    if !has_func && bin_ops == 1 {
        match only_op {
            Some(Tok::Plus) => "sum",
            Some(Tok::Minus) => "difference",
            Some(Tok::Star) => "product",
            Some(Tok::Slash) => "quotient",
            _ => "result",
        }
    } else {
        "result"
    }
}

pub fn evaluate_labelled(s: &str) -> Option<(f64, &'static str)> {
    let toks = lex(s)?;
    let mut p = Parser {
        toks: &toks,
        pos: 0,
        bin_ops: 0,
        only_op: None,
        has_const: false,
        has_func: false,
    };
    let v = p.expr()?;
    if p.pos != toks.len() || (p.bin_ops == 0 && !p.has_func && !p.has_const) {
        return None;
    }
    Some((v, label_of(p.bin_ops, p.only_op, p.has_func)))
}
