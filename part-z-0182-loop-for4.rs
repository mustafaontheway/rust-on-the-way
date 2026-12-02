fn main() {

    let ages = [22u8, 11, 4, 19, 35];

    let avg_age = calculate_avg_age(&ages);

    println!("Average age: {avg_age}")
}

fn calculate_avg_age(ages: &[u8]) -> f64 {

    let mut sum = 0u32;

    for age in ages {

        sum += *age as u32
    }

    sum as f64 / ages.len() as f64
}

// Average age: 18.2
