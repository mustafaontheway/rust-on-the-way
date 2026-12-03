fn main() {

    let mut players: Vec<Player> = Vec::new();

    players.push( Player { id: "au004296".to_string(), score: 96 } );

    players.push( Player { id: "kt002157".to_string(), score: 87 } );

    for player in &players {

        println!("Player ID: {} and score: {}", player.id, player.score)
    }
}

#[derive(Debug)]
struct Player {
    
    id: String,
    score: u16
}

// Player ID: au004296 and score: 96
// Player ID: kt002157 and score: 87
