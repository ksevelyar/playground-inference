mod process;
mod provider;
mod runner;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    runner::run().await;
}
