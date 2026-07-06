#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Currency {
    Dollar,
    Euro,
    Pound,
    Yen,
}

impl Currency {
    pub fn symbol(self) -> &'static str {
        match self {
            Currency::Dollar => "$",
            Currency::Euro => "€",
            Currency::Pound => "£",
            Currency::Yen => "¥",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CurrencySide {
    #[default]
    Suffix,
    Prefix,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArithOp {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Token<'a> {
    Number(f64),
    Op(ArithOp),
    Word(&'a str),
    Currency {
        value: f64,
        cur: Currency,
        side: CurrencySide,
    },
    PercentValue(f64),
    Percent,
}

const OP_SPLIT_CHARS: &[char] = &['+', '-', '*', '/'];

pub fn tokenize<'a>(input: &'a str) -> Vec<Token<'a>> {
    let mut out = Vec::new();

    for raw in input.split_whitespace() {
        for piece in split_ops(raw) {
            if let Some(o) = classify(piece) {
                out.push(o);
            }
        }
    }

    out
}

fn split_ops(raw: &str) -> Vec<&str> {
    if !raw.bytes().any(|b| b.is_ascii_digit()) {
        return vec![raw];
    }

    let mut pieces = Vec::new();
    let mut start = 0;

    for (i, c) in raw.char_indices() {
        if OP_SPLIT_CHARS.contains(&c) {
            if i > start {
                pieces.push(&raw[start..i]);
            }

            pieces.push(&raw[i..i + c.len_utf8()]);

            start = i + c.len_utf8();
        }
    }

    if start < raw.len() {
        pieces.push(&raw[start..]);
    }

    if pieces.is_empty() {
        return vec![raw];
    }

    pieces
}

fn classify(piece: &str) -> Option<Token<'_>> {
    match piece {
        "+" => return Some(Token::Op(ArithOp::Add)),
        "-" => return Some(Token::Op(ArithOp::Sub)),
        "*" => return Some(Token::Op(ArithOp::Mul)),
        "/" => return Some(Token::Op(ArithOp::Div)),
        _ => {}
    }

    if piece == "%" || piece.eq_ignore_ascii_case("percent") || piece.eq_ignore_ascii_case("pct") {
        return Some(Token::Percent);
    }

    if let Some((value, cur, side)) = currency_token(piece) {
        return Some(Token::Currency { value, cur, side });
    }

    if let Some(value) = percent_value_token(piece) {
        return Some(Token::PercentValue(value));
    }

    if let Some(n) = parse_num(piece) {
        return Some(Token::Number(n));
    }

    Some(Token::Word(piece))
}

fn parse_num(s: &str) -> Option<f64> {
    s.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn currency_of(c: char) -> Option<Currency> {
    match c {
        '$' => Some(Currency::Dollar),
        '€' => Some(Currency::Euro),
        '£' => Some(Currency::Pound),
        '¥' => Some(Currency::Yen),
        _ => None,
    }
}

fn currency_token(s: &str) -> Option<(f64, Currency, CurrencySide)> {
    let first = s.chars().next()?;
    let last = s.chars().last()?;

    if let Some(cur) = currency_of(first) {
        let v = parse_num(&s[first.len_utf8()..])?;

        return Some((v, cur, CurrencySide::Prefix));
    }

    if let Some(cur) = currency_of(last) {
        let v = parse_num(&s[..s.len() - last.len_utf8()])?;

        return Some((v, cur, CurrencySide::Suffix));
    }

    None
}

fn percent_value_token(s: &str) -> Option<f64> {
    if let Some(rest) = s.strip_suffix('%') {
        return parse_num(rest);
    }

    if let Some(rest) = s.strip_suffix("percent").filter(|r| !r.is_empty()) {
        return parse_num(rest);
    }

    if let Some(rest) = s.strip_suffix("pct").filter(|r| !r.is_empty()) {
        return parse_num(rest);
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_addition() {
        assert_eq!(
            tokenize("3 + 4"),
            vec![
                Token::Number(3.0),
                Token::Op(ArithOp::Add),
                Token::Number(4.0)
            ]
        );
    }

    #[test]
    fn no_arithmetic_operator() {
        assert_eq!(
            tokenize("There are 2 dogs"),
            vec![
                Token::Word("There"),
                Token::Word("are"),
                Token::Number(2.0),
                Token::Word("dogs")
            ]
        )
    }

    #[test]
    fn empty_input() {
        assert_eq!(tokenize(""), vec![]);
    }

    #[test]
    fn glued_operator() {
        assert_eq!(
            tokenize("3+4"),
            vec![
                Token::Number(3.0),
                Token::Op(ArithOp::Add),
                Token::Number(4.0)
            ]
        )
    }

    #[test]
    fn glued_operator_2() {
        assert_eq!(
            tokenize("9-3-1"),
            vec![
                Token::Number(9.0),
                Token::Op(ArithOp::Sub),
                Token::Number(3.0),
                Token::Op(ArithOp::Sub),
                Token::Number(1.0)
            ]
        )
    }

    #[test]
    fn negative_number() {
        assert_eq!(
            tokenize("-3"),
            vec![Token::Op(ArithOp::Sub), Token::Number(3.0)]
        )
    }

    #[test]
    fn hyphenated_word() {
        assert_eq!(tokenize("well-known"), vec![Token::Word("well-known")])
    }

    #[test]
    fn currency_20_dollar_prefix() {
        assert_eq!(
            tokenize("$20"),
            vec![Token::Currency {
                value: 20.0,
                cur: Currency::Dollar,
                side: CurrencySide::Prefix
            }]
        )
    }

    #[test]
    fn currency_20_dollar_suffix() {
        assert_eq!(
            tokenize("20$"),
            vec![Token::Currency {
                value: 20.0,
                cur: Currency::Dollar,
                side: CurrencySide::Suffix
            }]
        )
    }

    #[test]
    fn currency_15_euro_prefix() {
        assert_eq!(
            tokenize("€15"),
            vec![Token::Currency {
                value: 15.0,
                cur: Currency::Euro,
                side: CurrencySide::Prefix
            }]
        )
    }

    #[test]
    fn inf_rejection() {
        assert_eq!(tokenize("$inf"), vec![Token::Word("$inf")])
    }

    #[test]
    fn twenty_percent() {
        assert_eq!(tokenize("20%"), vec![Token::PercentValue(20.0)]);
        assert_eq!(tokenize("20pct"), vec![Token::PercentValue(20.0)]);
        assert_eq!(
            tokenize("20 percent"),
            vec![Token::Number(20.0), Token::Percent]
        );
    }

    #[test]
    fn standalone_percent() {
        assert_eq!(tokenize("%"), vec![Token::Percent]);
        assert_eq!(tokenize("percent"), vec![Token::Percent]);
    }

    // #[test]
    // fn covid_19() {
    //     assert_eq!(tokenize("covid-19"), vec![Token::Word("covid-19")])
    // }
}
