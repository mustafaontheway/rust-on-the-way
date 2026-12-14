//main.rs

mod company;

fn main() {
    
    let _emp_ayhan = company::Employee::new("Ayhan Bilir".to_string(), "ab006587".to_string(), Some(2400));

    // assume CEO salary must be kept secret

    let _ceo_aykan = company::Employee::new("Aykan Yönetir".to_string(), "ay0001".to_string(), None);
}

