const OP_SPLIT_CHARS: &[char] = &['+', '-', '*', '/'];
const NUMBER_WORDS: &[(&str, f64)] = &[
    ("zero", 0.0),
    ("one", 1.0),
    ("two", 2.0),
    ("three", 3.0),
    ("four", 4.0),
    ("five", 5.0),
    ("six", 6.0),
    ("seven", 7.0),
    ("eight", 8.0),
    ("nine", 9.0),
    ("ten", 10.0),
    ("eleven", 11.0),
    ("twelve", 12.0),
    ("thirteen", 13.0),
    ("fourteen", 14.0),
    ("fifteen", 15.0),
    ("sixteen", 16.0),
    ("seventeen", 17.0),
    ("eighteen", 18.0),
    ("nineteen", 19.0),
    ("twenty", 20.0),
    ("thirty", 30.0),
    ("forty", 40.0),
    ("fifty", 50.0),
    ("sixty", 60.0),
    ("seventy", 70.0),
    ("eighty", 80.0),
    ("ninety", 90.0),
    ("hundred", 100.0),
    ("thousand", 1000.0),
    ("million", 1_000_000.0),
];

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
    Quantity(f64),
    Times,
}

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

    if let Some(qty) = quantity_token(piece) {
        return Some(Token::Quantity(qty));
    }

    if let Some(n) = number_token(piece) {
        return Some(Token::Number(n));
    }

    if is_times_word(piece) {
        return Some(Token::Times);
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

pub fn is_count_unit(s: &str) -> bool {
    matches!(
        s.to_ascii_lowercase().as_str(),
        "time"
            | "times"
            | "x"
            | "copy"
            | "copies"
            | "piece"
            | "pieces"
            | "pcs"
            | "unit"
            | "units"
            | "qty"
    )
}

fn is_times_word(s: &str) -> bool {
    matches!(s.to_ascii_lowercase().as_str(), "time" | "times" | "x")
}

fn split_num_res(s: &str) -> Option<(&str, &str)> {
    let bytes = s.as_bytes();
    let mut i = 0;

    while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
        i += 1;
    }

    if i == 0 {
        return None;
    }

    Some((&s[..i], &s[i..]))
}

fn quantity_token(s: &str) -> Option<f64> {
    let (num, rest) = split_num_res(s)?;
    if rest.is_empty() {
        return None;
    }

    if is_count_unit(rest) {
        return parse_num(num);
    }

    None
}

fn number_word(s: &str) -> Option<f64> {
    NUMBER_WORDS
        .iter()
        .find(|(w, _)| w.eq_ignore_ascii_case(s))
        .map(|(_, v)| *v)
}

fn number_token(s: &str) -> Option<f64> {
    if let Some(n) = parse_num(s) {
        return Some(n);
    }

    number_word(s)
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

    #[test]
    fn quantities() {
        assert_eq!(tokenize("3x"), vec![Token::Quantity(3.0)]);
        assert_eq!(tokenize("3copies"), vec![Token::Quantity(3.0)]);
    }

    #[test]
    fn times() {
        assert_eq!(tokenize("x"), vec![Token::Times]);
        assert_eq!(
            tokenize("3 times 4"),
            vec![Token::Number(3.0), Token::Times, Token::Number(4.0)]
        );
    }

    #[test]
    fn number_as_word() {
        assert_eq!(tokenize("three"), vec![Token::Number(3.0)]);
        assert_eq!(tokenize("Twenty"), vec![Token::Number(20.0)]);
        assert_eq!(
            tokenize("Fifty Five"),
            vec![Token::Number(50.0), Token::Number(5.0)]
        );
        assert_eq!(
            tokenize("three times two"),
            vec![Token::Number(3.0), Token::Times, Token::Number(2.0)]
        );
    }

    // #[test]
    // fn covid_19() {
    //     assert_eq!(tokenize("covid-19"), vec![Token::Word("covid-19")])
    // }
}
