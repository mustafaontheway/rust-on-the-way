fn main() {

    let sr1 = calculate_sales_result(44_741_817, 37_654_999);

    println!("{sr1}");

    println!("{}", sr1 + 500000);
}

fn calculate_sales_result(sales: u128, cost: u128) -> i128 {

    let r = sales as i128 - cost as i128;

    if r > 0 {

        println!("Profit amount: {r} ₺");
        r
      
    } else if r < 0 {

        println!("Loss amount: {r} ₺");
        r
      
    } else {
      
        println!("No profit, no loss...");
        0
    }
}

// Profit amount: 7086818 ₺
// 7086818
// 7586818
