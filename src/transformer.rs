use crate::{
    expr::evaluate_labelled,
    latex::expand,
    tokenizer::{ArithOp, Currency, CurrencySide, Token, is_count_unit, tokenize},
};

const N_FEATURES: usize = 10;
const N_CLASSES: usize = 6;
const WEIGHTS: [[f64; N_FEATURES]; N_CLASSES] = [
    [3.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.09], // PercentOf
    [0.0, 3.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.07], // TotalCost
    [0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.04], // Arith
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.02], // Single
    [0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 3.0, 0.06], // PercentPrice
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.01], // Unknown
];
const STRUCT_SYMBOLS: &[char] = &['(', ')', '^'];
const SUPPORTED_FUNCS: &[&str] = &["sin", "cos", "tan", "sqrt", "log", "ln", "exp"];

#[derive(Debug, Default, PartialEq)]
struct State {
    numbers: Vec<f64>,
    ops: Vec<ArithOp>,
    quantities: Vec<f64>,
    prices: Vec<(f64, Currency)>,
    percents: Vec<f64>,
    has_percent: bool,
    currency: Option<Currency>,
    side: CurrencySide,
    units: Vec<String>,
    has_tax: bool,
    has_discount: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PercentDir {
    Discount,
    Tax,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Features {
    HasPercent = 0,
    HasPrice = 1,
    HasQty = 2,
    HasExplicitOp = 3,
    HasNumber = 4,
    TwoPlusNumbers = 5,
    OneValue = 6,
    TwoPlusValues = 7,
    HasTaxOrDiscount = 8,
    Bias = 9,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OpClass {
    PercentOf = 0,
    TotalCost = 1,
    Arith = 2,
    Single = 3,
    PercentPrice = 4,
    Unknown = 5,
}

#[derive(Debug, Clone, PartialEq)]
enum Latent {
    Arith {
        op: ArithOp,
        values: Vec<f64>,
        currency: Option<Currency>,
        side: CurrencySide,
    },
    TotalCost {
        quantities: Vec<f64>,
        prices: Vec<f64>,
        currency: Currency,
        side: CurrencySide,
    },
    PercentOf {
        rate: f64,
        base: f64,
    },
    Single {
        value: f64,
        currency: Option<Currency>,
        side: CurrencySide,
    },
    PercentPrice {
        price: f64,
        percent: f64,
        dir: PercentDir,
        currency: Option<Currency>,
        side: CurrencySide,
    },
    Unknown,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub value: f64,
    pub label: &'static str,
    pub currency: Option<Currency>,
    pub side: CurrencySide,
    pub unit: Option<String>,
}

impl Answer {
    pub fn to_sentence(&self) -> String {
        let num = fmt_num(self.value);
        let core = match (self.currency, self.side) {
            (Some(cur), CurrencySide::Suffix) => format!("{}{}", num, cur.symbol()),
            (Some(cur), CurrencySide::Prefix) => format!("{}{}", cur.symbol(), num),
            (None, _) => num,
        };

        match &self.unit {
            Some(u) => format!("{} is {} {}", self.label, core, u),
            None => format!("{} is {}", self.label, core),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    Unknown,
    NoMath,
}

pub struct Calculator;

impl Calculator {
    pub fn parse(input: &str) -> Result<Answer, ParseError> {
        let expanded = expand(input);
        let input = expanded.as_str();

        if let Some((value, label)) = evaluate_labelled(input) {
            return Ok(Answer {
                value,
                label,
                currency: None,
                side: CurrencySide::Suffix,
                unit: None,
            });
        }

        if look_structured(input) {
            return Err(ParseError::NoMath);
        }

        let tokens = tokenize(input);
        let state = embed(&tokens);

        if !has_anchor(&state) && has_noise(&tokens) {
            return Err(ParseError::NoMath);
        }

        let latent = attend(&state);

        match decode(&latent) {
            Some((value, label, currency, side)) => Ok(Answer {
                value,
                label,
                currency,
                side,
                unit: pick_noun(&state.units, value),
            }),
            None => Err(ParseError::Unknown),
        }
    }
}

fn look_structured(s: &str) -> bool {
    if s.chars().any(|c| STRUCT_SYMBOLS.contains(&c)) {
        return true;
    }

    let lower = s.to_ascii_lowercase();
    for word in lower.split(|c: char| !c.is_ascii_alphanumeric()) {
        if SUPPORTED_FUNCS.contains(&word) {
            return true;
        }
    }

    false
}

fn has_anchor(s: &State) -> bool {
    s.has_percent
        || s.has_tax
        || s.has_discount
        || !s.ops.is_empty()
        || !s.prices.is_empty()
        || !s.quantities.is_empty()
        || !s.percents.is_empty()
}

fn has_noise(tokens: &[Token<'_>]) -> bool {
    tokens.iter().any(|t| match t {
        Token::Word(w) => !is_match_keyword(w),
        _ => false,
    })
}

fn is_match_keyword(w: &str) -> bool {
    is_tax_word(w) || is_discount_word(w)
}

pub fn fmt_num(v: f64) -> String {
    let snapped = (v * 1e9).round() / 1e9;

    if snapped.fract() == 0.0 && snapped.abs() < 1e15 {
        format!("{}", snapped as i64)
    } else {
        format!("{snapped}")
    }
}

fn embed(tokens: &[Token<'_>]) -> State {
    let mut s = State::default();
    let mut i = 0;

    while i < tokens.len() {
        match &tokens[i] {
            Token::Number(n) => {
                let next = tokens.get(i + 1);

                if let Some(Token::Times) = next {
                    if matches!(tokens.get(i + 2), Some(Token::Number(_))) {
                        s.numbers.push(*n);
                        s.ops.push(ArithOp::Mul);
                        i += 2;

                        continue;
                    }

                    s.quantities.push(*n);
                    i += 2;
                    continue;
                }

                if let Some(Token::Word(w)) = next {
                    if is_count_unit(w) {
                        s.quantities.push(*n);
                        i += 2;

                        continue;
                    }

                    if is_count_noun(w) {
                        s.numbers.push(*n);
                        s.units.push((*w).to_string());
                        i += 2;

                        continue;
                    }
                }

                s.numbers.push(*n);
            }
            Token::Quantity(q) => s.quantities.push(*q),
            Token::Currency { value, cur, side } => {
                s.prices.push((*value, *cur));

                if s.currency.is_none() {
                    s.currency = Some(*cur);
                    s.side = *side;
                }
            }
            Token::PercentValue(v) => {
                s.percents.push(*v);
                s.has_percent = true;
            }
            Token::Percent => s.has_percent = true,
            Token::Op(op) => s.ops.push(*op),
            Token::Times => s.ops.push(ArithOp::Mul),
            Token::Word(w) => classify_word(w, &mut s),
        }

        i += 1;
    }

    s
}

fn bit(b: bool) -> f64 {
    if b { 1.0 } else { 0.0 }
}

fn value_list(s: &State) -> Vec<f64> {
    if !s.numbers.is_empty() {
        s.numbers.clone()
    } else {
        s.prices.iter().map(|(p, _)| *p).collect()
    }
}

fn features(s: &State) -> [f64; N_FEATURES] {
    let values = value_list(s);
    let mut f = [0.0; N_FEATURES];

    f[Features::HasPercent as usize] = bit(s.has_percent);
    f[Features::HasPrice as usize] = bit(!s.prices.is_empty());
    f[Features::HasQty as usize] = bit(!s.quantities.is_empty());
    f[Features::HasExplicitOp as usize] = bit(!s.ops.is_empty());
    f[Features::HasNumber as usize] = bit(!s.numbers.is_empty());
    f[Features::TwoPlusNumbers as usize] = bit(s.numbers.len() >= 2);
    f[Features::OneValue as usize] = bit(values.len() == 1);
    f[Features::TwoPlusValues as usize] = bit(values.len() >= 2);
    f[Features::HasTaxOrDiscount as usize] = bit(s.has_tax || s.has_discount);
    f[Features::Bias as usize] = 1.0;

    f
}

fn score(class: OpClass, phi: &[f64; N_FEATURES]) -> f64 {
    WEIGHTS[class as usize]
        .iter()
        .zip(phi.iter())
        .map(|(w, x)| w * x)
        .sum()
}

fn attend(s: &State) -> Latent {
    let phi = features(s);
    let candidates: [(OpClass, Option<Latent>); N_CLASSES] = [
        (OpClass::PercentOf, try_percent_of(s)),
        (OpClass::TotalCost, try_total_cost(s)),
        (OpClass::Arith, try_arith(s)),
        (OpClass::Single, try_single(s)),
        (OpClass::PercentPrice, try_precent_price(s)),
        (OpClass::Unknown, Some(Latent::Unknown)),
    ];

    candidates
        .into_iter()
        .filter_map(|(c, opt)| opt.map(|l| (c, l)))
        .max_by(|(ca, _), (cb, _)| score(*ca, &phi).total_cmp(&score(*cb, &phi)))
        .map(|(_, l)| l)
        .unwrap_or(Latent::Unknown)
}

fn try_percent_of(s: &State) -> Option<Latent> {
    if s.percents.is_empty() || s.numbers.is_empty() || s.has_tax || s.has_discount {
        return None;
    }

    Some(Latent::PercentOf {
        rate: s.percents[0],
        base: s.numbers[0],
    })
}

fn try_precent_price(s: &State) -> Option<Latent> {
    let dir = if s.has_discount {
        PercentDir::Discount
    } else if s.has_tax {
        PercentDir::Tax
    } else {
        return None;
    };

    let (price, currency) = match s.prices.first() {
        Some(&(p, cur)) => (p, Some(cur)),
        None => (*s.numbers.first()?, None),
    };

    let percent = match s.percents.first() {
        Some(&p) => p,
        None => {
            let rate_idx = if s.prices.is_empty() { 1 } else { 0 };
            *s.numbers.get(rate_idx)?
        }
    };

    Some(Latent::PercentPrice {
        price,
        percent,
        dir,
        currency,
        side: s.side,
    })
}

fn try_total_cost(s: &State) -> Option<Latent> {
    if s.quantities.is_empty() || s.prices.is_empty() || !s.ops.is_empty() {
        return None;
    }

    Some(Latent::TotalCost {
        quantities: s.quantities.clone(),
        prices: s.prices.iter().map(|(p, _)| *p).collect(),
        currency: s.currency.unwrap_or(Currency::Dollar),
        side: s.side,
    })
}

fn try_arith(s: &State) -> Option<Latent> {
    let op = s.ops.first().copied()?;
    let values = value_list(s);

    if values.len() < 2 {
        return None;
    }

    Some(Latent::Arith {
        op,
        values,
        currency: s.currency,
        side: s.side,
    })
}

fn try_single(s: &State) -> Option<Latent> {
    match value_list(s).as_slice() {
        [v] => Some(Latent::Single {
            value: *v,
            currency: s.currency,
            side: s.side,
        }),
        _ => None,
    }
}

fn apply(op: ArithOp, values: &[f64]) -> Option<f64> {
    let (first, rest) = values.split_first()?;

    Some(match op {
        ArithOp::Add => rest.iter().fold(*first, |a, b| a + b),
        ArithOp::Sub => rest.iter().fold(*first, |a, b| a - b),
        ArithOp::Mul => rest.iter().fold(*first, |a, b| a * b),
        ArithOp::Div => rest.iter().fold(*first, |a, b| a / b),
    })
}

fn label_of(op: ArithOp) -> &'static str {
    match op {
        ArithOp::Add => "sum",
        ArithOp::Sub => "difference",
        ArithOp::Mul => "product",
        ArithOp::Div => "quotient",
    }
}

fn decode(l: &Latent) -> Option<(f64, &'static str, Option<Currency>, CurrencySide)> {
    match l {
        Latent::Arith {
            op,
            values,
            currency,
            side,
        } => {
            let v = apply(*op, values)?;

            Some((v, label_of(*op), *currency, *side))
        }
        Latent::TotalCost {
            quantities,
            prices,
            currency,
            side,
        } => {
            let total: f64 = quantities
                .iter()
                .zip(prices.iter())
                .map(|(q, p)| q * p)
                .sum();

            Some((total, "total", Some(*currency), *side))
        }
        Latent::PercentOf { rate, base } => {
            Some((rate / 100.0 * base, "result", None, CurrencySide::Suffix))
        }
        Latent::Single {
            value,
            currency,
            side,
        } => Some((*value, "result", *currency, *side)),
        Latent::PercentPrice {
            price,
            percent,
            dir,
            currency,
            side,
        } => {
            let factor = match dir {
                PercentDir::Tax => 1.0 + percent / 100.0,
                PercentDir::Discount => 1.0 - percent / 100.0,
            };

            Some((price * factor, "result", *currency, *side))
        }
        Latent::Unknown => None,
    }
}

fn is_count_noun(s: &str) -> bool {
    !s.is_empty() && s.chars().all(|c| c.is_alphabetic()) && !is_percent_word(s)
}

fn pick_noun(units: &[String], value: f64) -> Option<String> {
    let singular = value == 1.0;
    let preferred = units
        .iter()
        .find(|u| singular != u.ends_with('s'))
        .or_else(|| units.first())?;

    if singular && preferred.ends_with('s') && preferred.len() > 1 {
        Some(preferred[..preferred.len() - 1].to_string())
    } else {
        Some(preferred.clone())
    }
}

fn is_tax_word(w: &str) -> bool {
    matches!(w.to_ascii_lowercase().as_str(), "tax" | "vat")
}

fn is_discount_word(w: &str) -> bool {
    matches!(w.to_ascii_lowercase().as_str(), "discount")
}

fn is_percent_word(w: &str) -> bool {
    is_tax_word(w) || is_discount_word(w)
}

fn classify_word(w: &str, s: &mut State) {
    if is_tax_word(w) {
        s.has_tax = true;
    } else if is_discount_word(w) {
        s.has_discount = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokenizer::tokenize;

    #[test]
    fn operation() {
        assert_eq!(
            embed(&tokenize("5 + 3")),
            State {
                numbers: vec![5.0, 3.0],
                ops: vec![ArithOp::Add],
                ..Default::default()
            }
        );
        assert_eq!(
            embed(&tokenize("3 times 4")),
            State {
                numbers: vec![3.0, 4.0],
                ops: vec![ArithOp::Mul],
                ..Default::default()
            }
        );
    }

    #[test]
    fn quantity() {
        assert_eq!(
            embed(&tokenize("3 times")),
            State {
                quantities: vec![3.0],
                ..Default::default()
            }
        );
        assert_eq!(
            embed(&tokenize("3 copies")),
            State {
                quantities: vec![3.0],
                ..Default::default()
            }
        );
    }

    #[test]
    fn currency() {
        assert_eq!(
            embed(&tokenize("$20")),
            State {
                prices: vec![(20.0, Currency::Dollar)],
                currency: Some(Currency::Dollar),
                side: CurrencySide::Prefix,
                ..Default::default()
            }
        );
        assert_eq!(
            embed(&tokenize("$20 15$")),
            State {
                prices: vec![(20.0, Currency::Dollar), (15.0, Currency::Dollar)],
                currency: Some(Currency::Dollar),
                side: CurrencySide::Prefix,
                ..Default::default()
            }
        );
    }

    #[test]
    fn percentage() {
        assert_eq!(
            embed(&tokenize("20%")),
            State {
                percents: vec![20.0],
                has_percent: true,
                ..Default::default()
            }
        );
        assert_eq!(
            embed(&tokenize("20 percent")),
            State {
                numbers: vec![20.0],
                has_percent: true,
                ..Default::default()
            }
        );
    }

    #[test]
    fn test_features() {
        assert_eq!(
            features(&embed(&tokenize("5 + 3"))),
            [0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0, 1.0]
        );
    }

    #[test]
    fn test_score() {
        assert_eq!(
            score(OpClass::Arith, &features(&embed(&tokenize("5 + 3")))),
            5.04
        );
    }

    #[test]
    fn attend_happy_path() {
        assert_eq!(
            attend(&embed(&tokenize("5 + 3"))),
            Latent::Arith {
                op: ArithOp::Add,
                values: vec![5.0, 3.0],
                currency: None,
                side: CurrencySide::Suffix
            }
        );
    }

    #[test]
    fn attend_empty_input() {
        assert_eq!(attend(&embed(&tokenize(""))), Latent::Unknown);
    }

    #[test]
    fn attend_two_candidate() {
        assert_eq!(
            attend(&embed(&tokenize("3x 20$"))),
            Latent::TotalCost {
                quantities: vec![3.0],
                prices: vec![20.0],
                currency: Currency::Dollar,
                side: CurrencySide::Suffix
            }
        );
    }

    #[test]
    fn noun() {
        assert_eq!(
            embed(&tokenize("2 dogs - 1 dog")),
            State {
                numbers: vec![2.0, 1.0],
                ops: vec![ArithOp::Sub],
                units: vec!["dogs".to_owned(), "dog".to_owned()],
                ..Default::default()
            }
        );

        assert_eq!(
            embed(&tokenize("2 dogs + 3 dogs")),
            State {
                numbers: vec![2.0, 3.0],
                ops: vec![ArithOp::Add],
                units: vec!["dogs".to_owned(), "dogs".to_owned()],
                ..Default::default()
            }
        );

        assert_eq!(
            embed(&tokenize("1 dog + 3 dogs")),
            State {
                numbers: vec![1.0, 3.0],
                ops: vec![ArithOp::Add],
                units: vec!["dog".to_owned(), "dogs".to_owned()],
                ..Default::default()
            }
        );

        assert_eq!(
            pick_noun(&["dogs".to_owned(), "dog".to_owned()], 2.0),
            Some("dogs".to_string())
        );
    }

    #[test]
    fn pick_noun_search_past_mismatch() {
        // "dog" is first but doesn't match the desired plural form -- a
        // naive units.first() would wrongly return "dog" here. This is
        // the case the previous pick_noun test (matching candidate
        // already first) didn't actually exercise.
        assert_eq!(
            pick_noun(&["dog".to_owned(), "dogs".to_owned()], 5.0),
            Some("dogs".to_string())
        );
    }

    #[test]
    fn parse_noun_to_sentence() {
        assert_eq!(
            Calculator::parse("2 dogs - 1 dog").unwrap().to_sentence(),
            "difference is 1 dog"
        );
        assert_eq!(
            Calculator::parse("3 dogs + 4 dogs").unwrap().to_sentence(),
            "sum is 7 dogs"
        );
        assert_eq!(
            Calculator::parse("1 dog + 2 dogs").unwrap().to_sentence(),
            "sum is 3 dogs"
        );
        assert_eq!(
            Calculator::parse("5 + 3").unwrap().to_sentence(),
            "sum is 8"
        );
    }

    #[test]
    fn percent_price() {
        assert_eq!(
            attend(&embed(&tokenize("10 tax 7%"))),
            Latent::PercentPrice {
                price: 10.0,
                percent: 7.0,
                dir: PercentDir::Tax,
                currency: None,
                side: CurrencySide::Suffix
            }
        );

        assert_eq!(
            Calculator::parse("10 tax 7%").unwrap().to_sentence(),
            "result is 10.7"
        );

        assert_eq!(
            Calculator::parse("iphone 30211 vat 10%")
                .unwrap()
                .to_sentence(),
            "result is 33232.1"
        );
    }

    #[test]
    fn percent_price_discount() {
        assert_eq!(
            attend(&embed(&tokenize("5 discount 10%"))),
            Latent::PercentPrice {
                price: 5.0,
                percent: 10.0,
                dir: PercentDir::Discount,
                currency: None,
                side: CurrencySide::Suffix
            }
        );

        assert_eq!(
            Calculator::parse("5 discount 10%").unwrap().to_sentence(),
            "result is 4.5"
        );
    }

    #[test]
    fn percent_price_without_percent_symbol() {
        // "10 tax 7" -- no "%" anywhere -- reads the trailing bare number
        // as the rate via try_precent_price's rate_idx fallback.
        assert_eq!(
            Calculator::parse("10 tax 7").unwrap().to_sentence(),
            "result is 10.7"
        );
    }

    #[test]
    fn tax_and_discount_words_not_captured_as_noun() {
        // Proves the section-3b fix directly: "tax"/"vat"/"discount"
        // must never end up in State.units, or they'd get echoed in the
        // answer like a subject noun ("result is 10 tax").
        assert_eq!(
            embed(&tokenize("10 tax")),
            State {
                numbers: vec![10.0],
                has_tax: true,
                ..Default::default()
            }
        );
        assert_eq!(
            embed(&tokenize("10 vat")),
            State {
                numbers: vec![10.0],
                has_tax: true,
                ..Default::default()
            }
        );
        assert_eq!(
            embed(&tokenize("10 discount")),
            State {
                numbers: vec![10.0],
                has_discount: true,
                ..Default::default()
            }
        );
    }

    #[test]
    fn test_precendence() {
        assert_eq!(
            Calculator::parse("2 + 3 * 4").unwrap().to_sentence(),
            "result is 14"
        );

        assert_eq!(
            Calculator::parse("(2 + 3) * 4").unwrap().to_sentence(),
            "result is 20"
        );
    }

    #[test]
    fn test_power_and_implicit_multiplication() {
        assert_eq!(
            Calculator::parse("2 ^ 3").unwrap().to_sentence(),
            "result is 8"
        );

        assert_eq!(
            Calculator::parse("2(3)").unwrap().to_sentence(),
            "product is 6"
        );

        assert_eq!(
            Calculator::parse("2 ^ 3 ^ 2").unwrap().to_sentence(),
            "result is 512"
        );

        assert_eq!(
            Calculator::parse("2 ^ -1").unwrap().to_sentence(),
            "result is 0.5"
        );

        assert_eq!(
            Calculator::parse("2 ^ 2 * 3").unwrap().to_sentence(),
            "result is 12"
        );
    }

    #[test]
    fn test_constants() {
        assert_eq!(
            Calculator::parse("pi").unwrap().to_sentence(),
            "result is 3.141592654"
        );

        assert_eq!(
            Calculator::parse("2 pi").unwrap().to_sentence(),
            "product is 6.283185307"
        );

        assert_eq!(
            Calculator::parse("2 * pi").unwrap().to_sentence(),
            "product is 6.283185307"
        );
    }

    #[test]
    fn test_functions() {
        assert_eq!(
            Calculator::parse("sqrt(2)").unwrap().to_sentence(),
            "result is 1.414213562"
        );

        assert_eq!(
            Calculator::parse("3 sqrt(4)").unwrap().to_sentence(),
            "result is 6"
        );

        assert_eq!(
            Calculator::parse("sin(0) + 1").unwrap().to_sentence(),
            "result is 1"
        );
    }

    #[test]
    fn test_error_no_math() {
        assert_eq!(Calculator::parse("sqrt(-1)"), Err(ParseError::NoMath));

        assert_eq!(Calculator::parse("5 banana"), Err(ParseError::NoMath));

        assert_eq!(Calculator::parse("hello"), Err(ParseError::NoMath));
    }

    #[test]
    fn test_latex_preprocessor() {
        assert_eq!(
            Calculator::parse("\\frac{6}{2}").unwrap().to_sentence(),
            "quotient is 3"
        );

        assert_eq!(
            Calculator::parse("\\frac{2 + 3}{4}").unwrap().to_sentence(),
            "result is 1.25"
        );

        assert_eq!(
            Calculator::parse("2 \\pi").unwrap().to_sentence(),
            "product is 6.283185307"
        );

        assert_eq!(
            Calculator::parse("3 \\times 4").unwrap().to_sentence(),
            "product is 12"
        );

        assert_eq!(
            Calculator::parse("12 \\div 3").unwrap().to_sentence(),
            "quotient is 4"
        );

        assert_eq!(
            Calculator::parse("\\left( 1 + 2 \\right) \\times 4")
                .unwrap()
                .to_sentence(),
            "result is 12"
        );

        assert_eq!(Calculator::parse("\\frac{1}{0}"), Err(ParseError::NoMath));
    }
}
