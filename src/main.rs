use std::io;

fn main() {
    // Greet the user
    title();
    // Get the cabinet's dimensions
    let cabinet_dimensions: (usize, usize, usize) = get_cabinet_spec();
    // Calculate the area of the specified cabinet and door/s
    let total_area: f64 = calculate_total_area(cabinet_dimensions);
}

fn title() {
    println!("-- Cabinet Costing --");
    println!("Fill in the details the program asks for an receive a cabinet cost.");
}

fn calculate_total_area(cabinet_dimensions: (usize, usize, usize)) -> f64 {
    let area: f64 = calculate_cabinet_area(cabinet_dimensions);
    let door_area: f64 = calculate_door_area(cabinet_dimensions);
    let total_area: f64 = area + door_area;
    total_area
}

fn calculate_door_area(cabinet_dimensions: (usize, usize, usize)) -> f64 {
    let (height, width, depth) = cabinet_dimensions;
    let door_quantity: usize = get_whole_number_with_question("How many doors? (0, 1 or 2)", 0, 2, "Please enter a number from 0 to 2");
    if door_quantity == 1 {
        let door_height: usize = height - 5;
        let door_width: usize = width - 4;
        let door_area: f64 = panel_area(door_width, door_height);
        door_area
    } else if door_quantity == 2 {
        let door_height: usize = height - 5;
        let door_width: usize = width - 7;
        let door_area: f64 = panel_area(door_width, door_height);
        door_area
    } else {
        0.0
    }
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
    let height: usize = get_whole_number_with_question("Cabinet Height:", 360, 2500, "Please enter a number between 360 and 2500");
    let width: usize = get_whole_number_with_question("Cabinet Width:", 150, 1200, "Please enter a number between 150 and 1200");
    let depth: usize = get_whole_number_with_question("Cabinet Depth:", 200, 750, "Please enter a number between 200 and 750");

    (height, width, depth)
}

fn get_whole_number_with_question(question: &str, lower: usize, upper: usize, error_message: &str) -> usize {
    loop {
        println!("{question}");
        let mut input: String = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim().parse() {
            Ok(num) if num >= lower && num <= upper => return num,
            _ => println!("{error_message}"),
        }
    }
}