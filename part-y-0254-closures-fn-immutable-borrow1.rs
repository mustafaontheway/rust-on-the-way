fn main() {

    // It can be called many times without changing anything

    let name = String::from("Mustafa Buyukdereli");

    let greeting = || println!("Welcome {name}!");

    greeting();

    greeting();

    println!("{name}");
}

