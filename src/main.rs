mod lexer;

fn main() {
    let source = "1 + (3 * 2) / 2 - 1";
    
    let mut lexer = lexer::Lexer::new(source);
    let tokens = lexer.lex();

    // println!("{}", tokens.len());
    for token in &tokens {
        println!("{:?}", token);
    }
}
