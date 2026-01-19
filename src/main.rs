use tokio::time::{interval, Duration};

#[tokio::main]
async fn main() {
    let worker = tokio::spawn(async {
        let mut ticker = interval(Duration::from_secs(1));
        let mut count = 0;
        let max_ticks = 5;

        loop {
            ticker.tick().await;
            count += 1;
            println!("tick {}", count);

            if count >= max_ticks {
                println!("Worker finished cleanly.");
                break;
            }
        }
    });

    worker.await.unwrap();
}
