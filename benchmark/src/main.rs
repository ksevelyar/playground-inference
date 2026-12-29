mod benchmark;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    benchmark::run().await;
}
