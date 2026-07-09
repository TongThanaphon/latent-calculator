use crate::tokenizer::{ArithOp, Currency, CurrencySide, Token, is_count_unit};

const N_FEATURES: usize = 9;
const N_CLASSES: usize = 5;
const WEIGHTS: [[f64; N_FEATURES]; N_CLASSES] = [
    [3.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.09], // PercentOf
    [0.0, 3.0, 3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.07], // TotalCost
    [0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 2.0, 0.04], // Arith
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.02], // Single
    [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.01], // Unknown
];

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
    Bias = 8,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum OpClass {
    PercentOf = 0,
    TotalCost = 1,
    Arith = 2,
    Single = 3,
    Unknown = 4,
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
            Token::Word(_) => {}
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
            [0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 1.0, 1.0]
        );
    }

    #[test]
    fn test_score() {
        assert_eq!(
            score(OpClass::Arith, &features(&embed(&tokenize("5 + 3")))),
            5.04
        );
    }
}
