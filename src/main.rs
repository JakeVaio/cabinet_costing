use std::io;

fn main() {
    title();
    let cabinet_dimensions: (usize, usize, usize) = get_cabinet_spec();
}

fn title() {
    println!("-- Cabinet Costing --");
    println!("Fill in the details the program asks for an receive a cabinet cost.");
}

fn get_cabinet_spec() -> (usize, usize, usize) {
    let height: usize = get_whole_number_with_question("Cabinet Height:");
    let width: usize = get_whole_number_with_question("Cabinet Width:");
    let depth: usize = get_whole_number_with_question("Cabinet Depth:");

    (height, width, depth)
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