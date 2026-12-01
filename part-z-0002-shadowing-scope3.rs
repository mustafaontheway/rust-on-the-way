fn main() {

    let age = "17 ";

    let age: u8 = age.trim().parse().unwrap();

    let age: u8 = age + 10;

    println!("Real age: {age}")
}

// Real age: 27
