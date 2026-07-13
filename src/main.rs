mod expr;
mod latex;
mod tokenizer;
mod transformer;

fn main() {
    let inputs = [
        "5 + 3",
        "4 times 2",
        "$20",
        "3x of $20",
        "20% 5",
        "Hello",
        "2 dogs - 1 dog",
        "3 dogs + 4 dogs",
        "2 dogs",
        "1 dog + 2 dogs",
        "sqrt(-1)",
    ];

    for input in inputs {
        match transformer::Calculator::parse(input) {
            Ok(answer) => println!("{} -> {}", input, answer.to_sentence()),
            Err(_) => println!("{} -> sorry, I could not understand that", input),
        }
    }
}
