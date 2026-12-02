fn main() {

    let mut members: [&str; 6] = [""; 6];

    members[2] = "Hakan";

    println!("{members:?}");

    //members[17] = "Lorem"; //  ^^^^^^^^^^^ index out of bounds: the length is 6 but the index is 17

    let mut members_plus = members.to_vec();

    members_plus.push("Member 1");
    members_plus.push("Member 2");
    members_plus.push("Member 3");
    members_plus.push("Member 4");
    members_plus.push("Member 5");
    members_plus.push("Member 6");

    members_plus[0] = "Member 0";

    println!("{members_plus:?}");
}

// ["", "", "Hakan", "", "", ""]

// ["Member 0", "", "Hakan", "", "", "", "Member 1", "Member 2", "Member 3", "Member 4", "Member 5", "Member 6"]
