use crate::tokenizer::{ArithOp, Currency, CurrencySide, Token, is_count_unit};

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
}
