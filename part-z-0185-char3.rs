fn main() {

    let password = "Qwer1234.şş";

    let is_valid = 

        password.chars().any(|c| c.is_ascii_lowercase()) &&
        password.chars().any(|c| c.is_ascii_uppercase()) &&
        password.chars().any(|c| c.is_ascii_digit()) &&
        password.chars().any(|c| c.is_ascii_punctuation())&&
        password.chars().all(|c| c.is_ascii());

    println!("{is_valid}") // false
}

