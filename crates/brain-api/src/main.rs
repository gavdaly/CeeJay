#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("Starting brain-api...");
    println!("Core status: {}", brain_core::init_core());
    Ok(())
}
