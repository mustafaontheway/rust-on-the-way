use std::collections::HashMap;

fn main() {

    let mut employees: HashMap<u16, Employee> = HashMap::new();

    employees.insert(1, Employee { id: "au004296".to_string(), full_name: "Aydın Uçar".to_string(), salary_usd: 2000 });
}

struct Employee {

    id: String,
    full_name: String,
    salary_usd: u16
}
