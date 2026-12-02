fn main() {

    let content = ["myphoto.png", "info.txt", "you.jpeg", "sales.xlsx", "budget.xlsx", "data.xls"];

    let mut excel_files: Vec<&str> = Vec::new();

    for c in content {

        if c.ends_with(".xlsx") | c.ends_with("xls") {

            excel_files.push(c);
        }
    }

    println!("Excel files: {excel_files:?}")
}

// Excel files: ["sales.xlsx", "budget.xlsx", "data.xls"]
