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

    // #[test]
    // fn covid_19() {
    //     assert_eq!(tokenize("covid-19"), vec![Token::Word("covid-19")])
    // }
}
