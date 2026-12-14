fn main() {

    dummy::dummy_func();

    //dummy_func(); // cannot find function `dummy_func` in this scope
}

// Module func => To call one from outside, it must be pub

mod dummy {

    pub fn dummy_func() {

        println!("Hi there!")
    }
}
