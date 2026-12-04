fn main() {

    let modr = modulo_calc(65472, 12);
    println!("{modr:?}");

    let modr = modulo_calc(36587, 12);
    println!("{modr:?}");

    let modr = modulo_calc(-36587, 0);
    println!("{modr:?}");
}


fn modulo_calc(number: i128, divisor: i128) -> Option<i128> {

    match divisor {
        
        0 => None,
        _ => Some(number % divisor),
    }
}

// Some(0)
// Some(11)
// None
