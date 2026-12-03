fn main() {

    let mut players: Vec<Player> = Vec::new();

    players.push( Player { id: "au004296".to_string(), score: 96 } );

    players.push( Player { id: "kt002157".to_string(), score: 87 } );

    let mut total_score = 0;

    for player in &players {

        total_score += player.score;
    }

    println!("Total score: {total_score}")
}

#[derive(Debug)]
struct Player {
    
    id: String,
    score: u16
}

//Total score: 183
