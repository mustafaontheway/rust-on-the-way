fn main() {

    let mut name = String::from("Mustafa Buyukdereli");

    let mut greeting = || {

        if !name.starts_with("Dear") {

            name = format!("Dear {name}");
        }

        println!("Welcome, {name}!")
    };

    greeting();

    greeting();

    println!("{name}"); 
}

// Welcome, Dear Mustafa Buyukdereli!
// Welcome, Dear Mustafa Buyukdereli!
// Dear Mustafa Buyukdereli
