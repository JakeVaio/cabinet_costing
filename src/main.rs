use std::io;

fn main() {
    title();
}

fn title() {
    println!("-- Cabinet Costing --");
    println!("Fill in the details the program asks for an receive a cabinet cost.");
}

fn get_whole_number_with_question(question: &str) -> usize {
    loop {
        println!("{question}");
        let mut input: String = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim().parse() {
            Ok(num) => return num,
            Err(_) => println!("Please enter a whole number."),
        }
    }
}