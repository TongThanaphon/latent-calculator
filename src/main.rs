mod tokenizer;
mod transformer;

fn main() {
    println!("{:?}", tokenizer::tokenize("4443.5 x"));
}
