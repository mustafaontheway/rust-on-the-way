fn main() {

}

// self refers to the current module. It is mostly used to be explicit about where an item lives within a path

mod company {

    pub const FIXED_COST: u128 = 7_655_000;

    pub fn calc_profit(sales_amount: u128) -> Option<u128> {
            
            self::dummy();

            if sales_amount > self::FIXED_COST {

                Some(sales_amount - self::FIXED_COST)
            } else {
                None
            }   
    }

    pub fn dummy() {

        println!("Dummy")
    }
}

