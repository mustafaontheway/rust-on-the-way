fn main() {

    let mut v = vec![1, 2, 3, 4, 5, 6];

    v.retain(|n| n % 2 == 0);

    println!("{:?}", v);

    let mut evens: Vec<i32> = Vec::new();

    for num in v {

        if num % 2 == 0 {

            evens.push(num);
        }
    }

    v = evens;

    println!("{:?}", v)
}

// [2, 4, 6]
// [2, 4, 6]
