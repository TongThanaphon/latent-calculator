mod tokenizer;
mod transformer;

fn main() {
    let inputs = ["5 + 3", "7 / 2", "$20", "3x of $20", "20% 5", "Hello"];

    for input in inputs {
        match transformer::Calculator::parse(input) {
            Ok(answer) => println!("{} -> {}", input, answer.to_sentence()),
            Err(_) => println!("{} -> sorry, I could not understand that", input),
        }
    }
}
