fn main() {

    let mut players: Vec<Player> = Vec::new();

    players.push( Player { id: "au004296".to_string(), score: 96 } );

    players.push( Player { id: "kt002157".to_string(), score: 37 } );

    players.push( Player { id: "zk009657".to_string(), score: 85 } );

    let mut success_p: Vec<Player> = Vec::new();

    for player in &players {

        if player.score > 90 {

            success_p.push(player.clone()); 
        }
    } 

    println!("{success_p:?}")
}

#[derive(Debug, Clone)]
struct Player {
    
    id: String,
    score: u16
}

// [Player { id: "au004296", score: 96 }]
