fn main() {

    // It can be called many times without changing anything

    let name = String::from("Mustafa Buyukdereli");

    let greeting = || println!("Welcome {name}!");

    greeting();

    greeting();

    greet_person(name);

    //println!("{name}"); // Error! => borrow of moved value: `name`
}

fn greet_person(name: String) {

    println!("Welcome {name}!");
}
