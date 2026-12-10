fn main() {

    let name = "Aygun".to_string();

    let ages = vec![2u8, 10, 21];

    // It can only be called a single time

    let print_and_consume = move || { // move keyword is optional

        let _name = name;
        let _ages = ages;

        println!("Her name is {_name}");

        println!("Ages are: {_ages:?}")
    };

    print_and_consume();

    //print_and_consume(); //Error => use of moved value: `print_and_consume`  
}

// Her name is Aygun
// Ages are: [2, 10, 21]
