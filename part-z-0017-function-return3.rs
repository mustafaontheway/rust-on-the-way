fn main() {

    let r1 = div_nums(12, 0);

    println!("{r1:?}")
}

fn div_nums(x: i128, y: i128) -> DivRules {

    if y == 0 {

        DivRules::ZeroDivision(format!("Divisior is zero! Zero division error: '{x} / {y}'!"))
    } 

    else {

        DivRules::Success(x as f64 / y as f64)
    }
}

#[derive(Debug)]
enum DivRules {

    ZeroDivision(String),
    Success(f64)
}

// ZeroDivision("Divisior is zero! Zero division error: '12 / 0'!")
