fn main() {

    let _addition = calculus::arithmetic::add(21, 12);

    let _d = calculus::advanced::derivative_of_func();
}

mod calculus {

    pub mod arithmetic {

        pub fn add(x: i128, y: i128) -> i128 {
            x + y
        }
    }

    pub mod advanced {

        #[allow(dead_code)]
        pub fn derivative_of_func() {

            ()
        }
    }
}
