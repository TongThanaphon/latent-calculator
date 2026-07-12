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
            _ => None,
        }
    }
}

fn apply_pow(base: f64, exp: f64) -> Option<f64> {
    if base == 0.0 && exp < 0.0 {
        return None;
    }

    let r = base.powf(exp);
    r.is_finite().then_some(r)
}

fn is_implicit_starter(t: Tok) -> bool {
    matches!(t, Tok::LParen)
}

fn label_of(bin_ops: usize, only_op: Option<Tok>) -> &'static str {
    if bin_ops == 1 {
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
    };
    let v = p.expr()?;
    if p.pos != toks.len() || p.bin_ops == 0 {
        return None;
    }
    Some((v, label_of(p.bin_ops, p.only_op)))
}
