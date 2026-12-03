use std::io;

fn main() {
    // Greet the user
    title();
    // Get the cabinet's dimensions
    let cabinet_dimensions: (usize, usize, usize) = get_cabinet_spec();
    // Calculate the area of the specified cabinet
    let area: f64 = calculate_cabinet_area(cabinet_dimensions);
}

fn title() {
    println!("-- Cabinet Costing --");
    println!("Fill in the details the program asks for an receive a cabinet cost.");
}

fn calculate_cabinet_area(cabinet_dimensions: (usize, usize, usize)) -> f64 {
    let (height, width, depth) = cabinet_dimensions;

    let gable: f64 = 2f64 * panel_area(height, depth);
    let top_and_bottom: f64 = panel_area(width, depth);
    let back: f64 = panel_area(height, width);

    let area: f64 = gable + gable + top_and_bottom + back;

    area
}

fn panel_area(a_cm: usize, b_cm: usize) -> f64 {
    let panel_area: f64 = a_cm as f64 * b_cm as f64;
    panel_area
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