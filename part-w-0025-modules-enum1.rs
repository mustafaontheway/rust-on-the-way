#[derive(Debug)]
pub enum Departments {
    
    FinTech,
    GameDev,
    Operations,
    Finance,
    Sales,
    Marketing,
    HR,
    Audit
}

#[derive(Debug)]
pub struct Employee {

    pub name: String,
    pub id: String,
    pub department: Departments,
    salary: Option<u16> // not public
}

impl Employee {

    pub fn new(name: String, id: String, department: Departments, salary: Option<u16>) -> Self {

        Self { name, id, department, salary }
    }
}
