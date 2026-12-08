fn main() {

    let ages = vec![17u8, 24, 4, 96, 15, 81];

    let ages_plus_5: Vec<u8> = ages.iter().map(|age| age + 5).collect();

    println!("{ages_plus_5:?}") // [22, 29, 9, 101, 20, 86]
}

