fn main() {

    pass_or_fail(57);

    pass_or_fail(96);

    pass_or_fail(105);
}

fn pass_or_fail(score: u8) {

    match score {
        
        0..=69 => println!("You fail and score: {score}"),
        70..=100 => println!("You pass and score: {score}"),
        _ => println!("Score value must be between 0 and 100")
    }
}

// You fail and score: 57
// You pass and score: 96
// Score value must be between 0 and 100
