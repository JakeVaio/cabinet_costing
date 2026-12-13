use std::io;

struct CabinetSpecification {
    height: u32,
    width: u32,
    depth: u32,
    shelves: u32,
    door_quantity: u32,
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

const PRICE_PER_SQUARE_METRE: f64 = 47.50;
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
    title();
    let cabinet_specifications: CabinetSpecification = get_cabinet_specification();
    let total_area: f64 = calculate_total_area(&cabinet_specifications);
    let board_cost: f64 = calculate_board_cost(total_area);
    let handle_cost: f64 = calculate_handle_cost(&cabinet_specifications);
    let cost_summary: CostSummary = calculate_totals(&board_cost, &handle_cost);
    let big_job: &str = calculate_big_job(&cost_summary);
    print_output(
        &cabinet_specifications,
        &total_area,
        &cost_summary,
        big_job,
    );
}

fn title() {
    println!("-- Cabinet Costing --");
    println!("Fill in the details the program asks for an receive a cabinet cost.");
}

fn calculate_big_job(cost_summary: &CostSummary) -> &str {
    if cost_summary.grand_total < 100.0 {
        "Small job - send via courier"
    } else if cost_summary.grand_total > 100.0 && cost_summary.grand_total < 200.0 {
        "Big Job - Book a van"
    } else {
        "Really big job - Book a lorry"
    }
}

fn print_output(
    cabinet_specification: &CabinetSpecification,
    total_area: &f64,
    cost_summary: &CostSummary,
    big_job: &str,
) {
    println!(
        "Cabinet specification - Height: {}, Width: {}, Depth: {}",
        cabinet_specification.height, cabinet_specification.width, cabinet_specification.depth
    );
    println!(
        "Doors: {}, Shelves: {}",
        cabinet_specification.door_quantity, cabinet_specification.shelves
    );
    match cabinet_specification.handle {
        Some(handle) => println!(
            "Handle: (x{}) {} (£{:.2})",
            cabinet_specification.door_quantity, handle.name, handle.cost
        ),
        None => println!("Handle: None"),
    }
    println!("Total area is {:.2}", total_area);
    println!("{}", big_job);
    println!("---------------");
    println!("Subtotal: £{:.2}", cost_summary.sub_total);
    println!("Vat amount: £{:.2}", cost_summary.vat_amount);
    println!("Grand total: £{:.2}", cost_summary.grand_total);
}

fn calculate_board_cost(total_area: f64) -> f64 {
    total_area * PRICE_PER_SQUARE_METRE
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

fn calculate_total_area(cabinet_specification: &CabinetSpecification) -> f64 {
    let area: f64 = calculate_cabinet_area(cabinet_specification);
    let door_area: f64 = calculate_door_area(cabinet_specification);

    area + door_area
}

fn calculate_door_area(cabinet_specification: &CabinetSpecification) -> f64 {
    let cabinet = cabinet_specification;
    // Width deductions for doors are 2mm per left and right edge, plus 3mm center gap if there's two doors.
    let width_deduction: u32 = match cabinet.door_quantity {
        1 => 4,
        2 => 7,
        _ => return 0.0,
    };
    // Height deductions for doors are 2.5mm per top and bottom edge.
    let door_height: u32 = cabinet.height - 5;
    let door_width: u32 = cabinet.width - width_deduction;

    panel_area(door_width, door_height)
}

fn calculate_cabinet_area(cabinet_specification: &CabinetSpecification) -> f64 {
    let cabinet = cabinet_specification;
    let gables: f64 = 2f64 * panel_area(cabinet.height, cabinet.depth);
    let top_and_bottom: f64 = 2f64 * panel_area(cabinet.width, cabinet.depth);
    let back: f64 = panel_area(cabinet.height, cabinet.width);
    let shelves: f64 = cabinet.shelves as f64 * panel_area(cabinet.width, cabinet.depth);

    gables + top_and_bottom + back + shelves
}

fn panel_area(a_mm: u32, b_mm: u32) -> f64 {
    let a_m = a_mm as f64 / 1000.0;
    let b_m = b_mm as f64 / 1000.0;

    a_m * b_m
}

fn get_cabinet_specification() -> CabinetSpecification {
    let height: u32 = get_whole_number_with_question(
        "Cabinet Height:",
        360,
        2500,
        "Please enter a number between 360 and 2500",
    );
    let width: u32 = get_whole_number_with_question(
        "Cabinet Width:",
        150,
        1200,
        "Please enter a number between 150 and 1200",
    );
    let depth: u32 = get_whole_number_with_question(
        "Cabinet Depth:",
        200,
        750,
        "Please enter a number between 200 and 750",
    );
    let shelves: u32 = get_whole_number_with_question(
        "How many shelves?",
        0,
        5,
        "Please enter a number between 0 and 5",
    );
    let door_quantity: u32 = get_whole_number_with_question(
        "How many doors? (0, 1 or 2)",
        0,
        2,
        "Please enter a number from 0 to 2",
    );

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
        println!(
            "{}) {} - £{}",
            handle.choice_index, handle.name, handle.cost
        );
    }
    let handle_choice: u32 = get_whole_number_with_question(
        "Which handle would you like?",
        1,
        3,
        "Please enter a number between 1 and 3",
    );
    HANDLE_CHOICES[handle_choice as usize - 1]
}

fn get_whole_number_with_question(
    question: &str,
    lower: u32,
    upper: u32,
    error_message: &str,
) -> u32 {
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
