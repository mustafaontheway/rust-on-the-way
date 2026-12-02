fn main() {

    let mut members: [&str; 6] = [""; 6];

    members[2] = "Hakan";

    println!("{members:?}");

    //members[17] = "Lorem"; //  ^^^^^^^^^^^ index out of bounds: the length is 6 but the index is 17
}

// ["", "", "Hakan", "", "", ""]
