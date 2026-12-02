fn main() {

    let sentence = "Mustafa Buyukdereli was here!";

    let mut first_name = "";

    for txt in sentence.split_whitespace() {

        first_name = txt;

        break;
    }

    println!("My name is {first_name}.")
}

// My name is Mustafa.
