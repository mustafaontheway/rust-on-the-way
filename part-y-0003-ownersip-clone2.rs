fn main() {

    let d1 = Direction1::X;

    let _d2 = d1;

    //println!("{d1:?}"); // borrow of moved value: `d1`

    let d3 = Direction2::X;

    let _d4 = d3; 

    println!("{d3:?}") // X
}

#[derive(Debug)]
enum Direction1 {
    X,
    Y
}

#[derive(Debug, Copy, Clone)]
enum Direction2 {
    X,
    Y
}
