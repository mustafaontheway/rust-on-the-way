fn main() {

    let fixed_cost = 650_000;

    let profit_loss_calculator = |expected_sales: i32| expected_sales - fixed_cost ; 

    let sales_result = profit_loss_calculator(400_000);

    println!("Sales result (profit or loss): {sales_result}");

    let sales_result = profit_loss_calculator(730_000);

    println!("Sales result (profit or loss): {sales_result}");
}

// Sales result (profit or loss): -250000
// Sales result (profit or loss): 80000
