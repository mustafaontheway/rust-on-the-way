fn main() {

    let txt = "Büyük göğe yakın şemsiye var";

    println!("{}", txt.len()); // Bytes => ı, ü, ö, ğ

    println!("{}", txt.chars().count()); // Length
}

// 34
// 28
