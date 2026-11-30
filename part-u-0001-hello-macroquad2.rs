use macroquad::prelude::*;

#[macroquad::main("Hello!")]
async fn main() {
  
    loop {
        clear_background(BLACK);

        draw_text(
            "Hello Macroquad!",
            100.0,
            100.0,
            40.0,
            GREEN,
        );

        draw_rectangle(100.0, 150.0, 100.0, 100.0, RED);

        next_frame().await;
    }
}

// cargo run
