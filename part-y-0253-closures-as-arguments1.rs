fn main() {

    let ages = vec![17u8, 24, 4, 96, 15, 81];

    let adults: Vec<u8> = ages.iter().filter(|age| **age >= 18).copied().collect();

    println!("{adults:?}") // [24, 96, 81]
}

