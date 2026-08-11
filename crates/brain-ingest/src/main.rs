#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("Starting brain-ingest...");
    println!("Core status: {}", brain_core::init_core());
    Ok(())
}
