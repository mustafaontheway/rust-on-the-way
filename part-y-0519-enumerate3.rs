fn main() {

    let mut ages = vec![22u8, 17, 19, 81, 75];

    for (index, val) in ages.iter_mut().enumerate() {

        println!("Age{} + 2 = {}", index + 1, *val + 2)
    }
}

// Age1 + 2 = 24
// Age2 + 2 = 19
// Age3 + 2 = 21
// Age4 + 2 = 83
// Age5 + 2 = 77
