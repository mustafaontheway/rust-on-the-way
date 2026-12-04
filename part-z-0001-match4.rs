fn main() {

    calculation_result(3, 5555);

    calculation_result(0, 0);

    calculation_result(-65, 22);
}

fn calculation_result(x: i128, y: i128) {

    let s = x + y;

    match s {
        
        s if s > 0 => println!("Positive sum result: {s}"),
        s if s < 0 => println!("Negative sum result: {s}"),
        _ => println!("Zero!")
    }
}

// Positive sum result: 5558
// Zero!
// Negative sum result: -43
