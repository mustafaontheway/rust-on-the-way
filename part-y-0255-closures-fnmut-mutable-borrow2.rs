fn main() {

    let mut counter = 0;

    let mut counter_updater = |signature: bool| {

        if signature {

            counter += 1;

            println!("New counter value: {counter}")
        } else {

            counter -= 1;

            println!("New counter value: {counter}")
        }
    };

    counter_updater(true);

    counter_updater(true);

    counter_updater(false);

    println!("{counter}")
    
}

// New counter value: 1
// New counter value: 2
// New counter value: 1
// 1
