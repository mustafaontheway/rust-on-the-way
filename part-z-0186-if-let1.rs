fn main() {

    let ages = vec![17u8, 95, 33];

    let oldest = ages.get(1); // Option

    // let numeric_oldest = match oldest {
        
    //     Some(v) => *v,
    //     None => 0
    // };

    // println!("{}", numeric_oldest + 1); //96

    let numeric_oldest = if let Some(v) = oldest {
        *v
    }
    else {   
        0
    }; 

    println!("{}", numeric_oldest + 1) // 96
}

