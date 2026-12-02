fn main() {

    let txt = "Mustafa Buyukdereli was here! Are you there?";

    let mut a_counter = 0;

    for txt_part in txt.to_lowercase().split(" ") {

        for c in txt_part.chars() {

            if c == 'a' {

                a_counter += 1;
            }
        }
    }

    println!("Number of char 'a': {a_counter}")
}

// Number of char 'a': 4
