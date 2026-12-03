fn main() {

    let mut players: Vec<Player> = Vec::new();

    players.push( Player { id: "au004296".to_string(), score: 96 } );

    players.push( Player { id: "kt002157".to_string(), score: 87 } );

    println!("Players info: {:?}", players);
}

#[derive(Debug)]
struct Player {
    
    id: String,
    score: u16
}

// Players info: [Player { id: "au004296", score: 96 }, Player { id: "kt002157", score: 87 }]
