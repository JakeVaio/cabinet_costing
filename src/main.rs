use std::io;

struct CabinetSpecification {
    height: usize,
    width: usize,
    depth: usize,
    shelves: usize,
    door_quantity: usize,
    handle: Option<Handle>,
}

struct CostSummary {
    grand_total: f64,
    sub_total: f64,
    vat_amount: f64,
}

#[derive(Clone, Copy)]
struct Handle {
    choice_index: usize,
    name: &'static str,
    cost: f64,
}

const PRICE_PER_SQUARE_METER: f64 = 47.50;
const VAT_RATE: f64 = 0.20;
const HANDLE_CHOICES: [Handle; 3] = [
    Handle {
        choice_index: 1,
        name: "Sabine",
        cost: 4.99,
    },
    Handle {
        choice_index: 2,
        name: "Bow",
        cost: 6.99,
    },
    Handle {
        choice_index: 3,
        name: "T-Bar",
        cost: 2.99,
    },
];

fn main() {
    // Greet the user
    title();
    // Get the cabinet's dimensions
    let cabinet_specifications: CabinetSpecification = get_cabinet_specification();
    // Calculate the area of the specified cabinet and door/s
    let total_area: f64 = calculate_total_area(&cabinet_specifications);
    // Calculate the cost of the board
    let board_cost: f64 = calculate_board_cost(&total_area);
    // Calculate the cost for the handles
    let handle_cost: f64 = calculate_handle_cost(&cabinet_specifications);
    // Calculate the cost of the cabinet including board, handles and VAT
    let cost_summary: CostSummary = calculate_totals(&board_cost, &handle_cost);
    // Print the output
    print_output(&cabinet_specifications, &total_area, &cost_summary);
}

fn title() {
    println!("-- Cabinet Costing --");
    println!("Fill in the details the program asks for an receive a cabinet cost.");
}

fn print_output(cabinet: &CabinetSpecification, total_area: &f64, cost_summary: &CostSummary) {
    println!("Cabinet specification - Height: {}, Width: {}, Depth: {}", cabinet.height, cabinet.width, cabinet.depth);
    println!("Total area is {:.2}", total_area);
    println!("---------------");
    println!("Subtotal: £{:.2}", cost_summary.sub_total);
    println!("Vat amount: £{:.2}", cost_summary.vat_amount);
    println!("Grand total: £{:.2}", cost_summary.grand_total);
}

fn calculate_board_cost(total_area: &f64) -> f64 {
    total_area * PRICE_PER_SQUARE_METER
}

fn calculate_totals(board_cost: &f64, handle_cost: &f64) -> CostSummary {
    let sub_total: f64 = board_cost + handle_cost;
    let vat_amount: f64 = sub_total * VAT_RATE;
    let grand_total: f64 = sub_total * (1.0 + VAT_RATE);

    CostSummary {
        grand_total,
        sub_total,
        vat_amount,
    }
}

fn calculate_handle_cost(cabinet_specification: &CabinetSpecification) -> f64 {
    if let Some(handle) = cabinet_specification.handle {
        handle.cost * cabinet_specification.door_quantity as f64
    } else {
        0.0
    }
}

fn calculate_total_area(cabinet_specifications: &CabinetSpecification) -> f64 {
    let area: f64 = calculate_cabinet_area(cabinet_specifications);
    let door_area: f64 = calculate_door_area(cabinet_specifications);

    area + door_area
}

fn calculate_door_area(cabinet_specifications: &CabinetSpecification) -> f64 {
    let cabinet = cabinet_specifications;
    let width_deduction: usize = match cabinet.door_quantity {
        1 => 4,
        2 => 7,
        _ => return 0.0,
    };
    let door_height: usize = cabinet.height - 5;
    let door_width: usize = cabinet.width - width_deduction;

    panel_area(door_width, door_height)
}

fn calculate_cabinet_area(cabinet_specifications: &CabinetSpecification) -> f64 {
    let cabinet = cabinet_specifications;
    let gables: f64 = 2f64 * panel_area(cabinet.height, cabinet.depth);
    let top_and_bottom: f64 = 2f64 * panel_area(cabinet.width, cabinet.depth);
    let back: f64 = panel_area(cabinet.height, cabinet.width);
    let shelves: f64 = cabinet.shelves as f64 * panel_area(cabinet.width, cabinet.depth);

    gables + top_and_bottom + back + shelves
}

fn panel_area(a_mm: usize, b_mm: usize) -> f64 {
    let a_m = a_mm as f64 / 1000.0;
    let b_m = b_mm as f64 / 1000.0;

    a_m * b_m
}

fn get_cabinet_specification() -> CabinetSpecification {
    let height: usize = get_whole_number_with_question(
        "Cabinet Height:",
        360,
        2500,
        "Please enter a number between 360 and 2500");
    let width: usize = get_whole_number_with_question(
        "Cabinet Width:",
        150,
        1200,
        "Please enter a number between 150 and 1200");
    let depth: usize = get_whole_number_with_question(
        "Cabinet Depth:",
        200,
        750,
        "Please enter a number between 200 and 750");
    let shelves: usize = get_whole_number_with_question(
        "How many shelves?",
        0,
        5,
        "Please enter a number between 0 and 5");
    let door_quantity: usize = get_whole_number_with_question(
        "How many doors? (0, 1 or 2)",
        0,
        2,
        "Please enter a number from 0 to 2");

    let handle = if door_quantity == 0 {
        None
    } else {
        Some(get_handle_choice())
    };

    CabinetSpecification {
        height,
        width,
        depth,
        shelves,
        door_quantity,
        handle,
    }
}

fn get_handle_choice() -> Handle {
    println!("Handle options:");
    for handle in HANDLE_CHOICES {
        println!("{}) {} - £{}", handle.choice_index, handle.name, handle.cost);
    }
    let handle_choice = get_whole_number_with_question("Which handle would you like?", 1, 3, "Please enter a number between 1 and 3");
    HANDLE_CHOICES[handle_choice -1]
}

fn get_whole_number_with_question(
    question: &str,
    lower: usize,
    upper: usize,
    error_message: &str,
) -> usize {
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
