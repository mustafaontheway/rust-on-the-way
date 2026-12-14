pub struct Employee {

    pub name: String,
    pub id: String,
    salary: Option<u16> // not public
}

impl Employee {

    pub fn new(name: String, id: String, salary: Option<u16>) -> Self {

        Self { name, id, salary }
    }
}
