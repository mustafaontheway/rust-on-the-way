fn main() {

    println!("Company founder is {}", company::FOUNDER);

    let sales_profit_or_loss = company::sales_calculations::calc_profit(6_323_000);

    println!("Profit: {:?}", sales_profit_or_loss);

    let sales_profit_or_loss = company::sales_calculations::calc_profit(9_235_000);

    println!("Profit: {:?}", sales_profit_or_loss)
}

mod company {

    pub const FOUNDER: &'static str = "Mustafa Büyükdereli";

    pub mod sales_calculations {

        pub const FIXED_COST: u128 = 7_655_000;

        pub fn calc_profit(sales_amount: u128) -> Option<u128> {
            
            if sales_amount > FIXED_COST {

                Some(sales_amount - FIXED_COST)
            } else {
                None
            }
        }
    }
}

// Company founder is Mustafa Büyükdereli
// Profit: None
// Profit: Some(1580000)
