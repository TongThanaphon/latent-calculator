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
}

pub fn tokenize<'a>(input: &'a str) -> Vec<Token<'a>> {
    let mut out = Vec::new();

    for piece in input.split_whitespace() {
        if let Some(o) = classify(piece) {
            out.push(o);
        }
    }

    out
}

fn classify(piece: &str) -> Option<Token<'_>> {
    match piece {
        "+" => return Some(Token::Op(ArithOp::Add)),
        "-" => return Some(Token::Op(ArithOp::Sub)),
        "*" => return Some(Token::Op(ArithOp::Mul)),
        "/" => return Some(Token::Op(ArithOp::Div)),
        _ => {}
    }

    if let Some(n) = piece.parse::<f64>().ok() {
        return Some(Token::Number(n));
    }

    Some(Token::Word(piece))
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
}
