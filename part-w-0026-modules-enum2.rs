//main.rs

//use crate::company::Departments;

mod company;

fn main() {
    
    let _emp_ayhan = company::Employee::new("Ayhan Bilir".to_string(), "ab006587".to_string(), company::Departments::Finance, Some(2400));

    println!("{:?}", _emp_ayhan.department)
}

