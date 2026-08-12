use anyhow::Result;
use brain_core::{Config, OllamaClient};
use std::env;

const TINY_PNG_BYTES: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0xD5, 0xC4,
    0xCB, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x60, 0xF8, 0x0F, 0x00,
    0x01, 0x05, 0x01, 0x02, 0xDA, 0xA7, 0xBB, 0x56, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44,
    0xAE, 0x42, 0x60, 0x82,
];

#[tokio::main]
async fn main() -> Result<()> {
    let subcommand = env::args()
        .nth(1)
        .unwrap_or_else(|| "check-all".to_string());

    print_header();
    let config = check_config();

    let mut missing_count = check_directories(&config);

    println!("\n[3/5] Checking Ollama model server connectivity...");
    let ollama_client = OllamaClient::new(&config.ollama.base_url, config.ollama.timeout_seconds);
    let (is_ollama_online, ollama_failed) =
        check_ollama(&ollama_client, &config, &subcommand).await;
    missing_count += ollama_failed;

    missing_count += check_embedding(&ollama_client, &config, &subcommand, is_ollama_online).await;
    missing_count += check_vision(&ollama_client, &config, &subcommand, is_ollama_online).await;

    print_summary(missing_count);
    Ok(())
}

fn print_header() {
    println!("========================================");
    println!("        FAMILY BRAIN DOCTOR REPORT      ");
    println!("========================================\n");
}

fn check_config() -> Config {
    // 1. Config loading check
    print!("[1/5] Loading configuration... ");
    match Config::load_default() {
        Ok(cfg) => {
            println!("✅ SUCCESS");
            println!("      App Name      : {}", cfg.app.name);
            println!("      Environment   : {}", cfg.app.env);
            println!("      Chat Model    : {}", cfg.models.chat_model);
            println!("      Vision Model  : {}", cfg.models.vision_model);
            println!("      Embed Model   : {}", cfg.models.embedding_model);
            println!("      Ollama URL    : {}", cfg.ollama.base_url);
            cfg
        }
        Err(err) => {
            println!("❌ FAILED");
            println!("      Error: {err:#}");
            std::process::exit(1);
        }
    }
}

/// 2. Required data directories. Returns the number of missing ones.
fn check_directories(config: &Config) -> i32 {
    println!("\n[2/5] Checking required data directories...");
    let required_dirs = [
        ("Inbox Directory", &config.storage.inbox_dir),
        ("Originals Directory", &config.storage.originals_dir),
        ("Thumbnails Directory", &config.storage.thumbnails_dir),
        ("Receipts Directory", &config.storage.receipts_dir),
    ];

    let mut missing_count = 0;
    for (name, path) in required_dirs {
        if path.exists() {
            println!("   - {:<24} [{}] : ✅ OK", name, path.display());
        } else {
            println!(
                "   - {:<24} [{}] : ⚠️ MISSING (creating...)",
                name,
                path.display()
            );
            if let Err(e) = std::fs::create_dir_all(path) {
                println!("     Failed to create: {e}");
                missing_count += 1;
            } else {
                println!("     Successfully created!");
            }
        }
    }

    if let Some(db_parent) = config.storage.db_path.parent() {
        if db_parent.exists() {
            println!(
                "   - {:<24} [{}] : ✅ OK",
                "Database Parent Dir",
                db_parent.display()
            );
        } else {
            println!(
                "   - {:<24} [{}] : ⚠️ MISSING (creating...)",
                "Database Parent Dir",
                db_parent.display()
            );
            let _ = std::fs::create_dir_all(db_parent);
        }
    }
    missing_count
}

/// 3. Ollama connectivity. Returns `(server_reachable, failed_checks)`.
async fn check_ollama(
    ollama_client: &OllamaClient,
    config: &Config,
    subcommand: &str,
) -> (bool, i32) {
    match ollama_client.ping().await {
        Ok(version) => {
            println!(
                "   - Ollama Ping [{}] : ✅ REACHABLE (v{})",
                ollama_client.base_url(),
                version
            );
            match ollama_client.list_models().await {
                Ok(models) => {
                    println!("   - Local Models Found ({}) :", models.len());
                    for model in &models {
                        println!("       • {model}");
                    }
                    warn_missing_models(config, &models);
                }
                Err(err) => {
                    println!("   - Ollama List Models : ⚠️ FAILED ({err:#})");
                }
            }
            (true, 0)
        }
        Err(err) => {
            println!(
                "   - Ollama Ping [{}] : ❌ UNREACHABLE",
                ollama_client.base_url()
            );
            println!("     Error Details: {err:#}");
            println!("     👉 Suggestion: Ensure Ollama is running (`ollama serve` or `docker compose up -d`).");
            (false, i32::from(subcommand == "check-ollama"))
        }
    }
}

fn warn_missing_models(config: &Config, models: &[String]) {
    let chat_found = models.iter().any(|m| m.contains(&config.models.chat_model));
    let vision_found = models
        .iter()
        .any(|m| m.contains(&config.models.vision_model));
    let embed_found = models
        .iter()
        .any(|m| m.contains(&config.models.embedding_model));

    if !chat_found {
        println!(
            "     ⚠️ Chat model '{}' not found in Ollama. Pull with: `ollama pull {}`",
            config.models.chat_model, config.models.chat_model
        );
    }
    if !vision_found {
        println!(
            "     ⚠️ Vision model '{}' not found in Ollama. Pull with: `ollama pull {}`",
            config.models.vision_model, config.models.vision_model
        );
    }
    if !embed_found {
        println!(
            "     ⚠️ Embedding model '{}' not found in Ollama. Pull with: `ollama pull {}`",
            config.models.embedding_model, config.models.embedding_model
        );
    }
}

/// 4. Embedding endpoint check. Returns the number of failed checks.
async fn check_embedding(
    ollama_client: &OllamaClient,
    config: &Config,
    subcommand: &str,
    is_ollama_online: bool,
) -> i32 {
    println!("\n[4/5] Checking Embedding model endpoint...");
    if subcommand != "check-embedding" && subcommand != "check-all" {
        println!("   - ℹ️ Skipped (use subcommand `check-embedding` to run specifically)");
        return 0;
    }
    if !is_ollama_online {
        println!("   - ⚠️ SKIPPED (Ollama server is offline)");
        return 0;
    }

    let test_phrase = "Family Brain vector embedding diagnostic phrase";
    print!(
        "   - Testing model '{}' with prompt... ",
        config.models.embedding_model
    );
    match ollama_client
        .embed_text(&config.models.embedding_model, test_phrase)
        .await
    {
        Ok((vector, latency)) => {
            println!("✅ SUCCESS");
            println!("     • Vector Dimension : {} elements", vector.len());
            println!("     • Latency          : {latency:.2?}");
            println!(
                "     • First 3 Values   : {:?}",
                &vector[..vector.len().min(3)]
            );
            0
        }
        Err(err) => {
            println!("❌ FAILED");
            println!("     Error Details: {err:#}");
            println!(
                "     👉 Ensure model is pulled: `ollama pull {}`",
                config.models.embedding_model
            );
            i32::from(subcommand == "check-embedding")
        }
    }
}

/// 5. Vision endpoint check. Returns the number of failed checks.
async fn check_vision(
    ollama_client: &OllamaClient,
    config: &Config,
    subcommand: &str,
    is_ollama_online: bool,
) -> i32 {
    println!("\n[5/5] Checking Vision model endpoint...");
    if subcommand != "check-vision" && subcommand != "check-all" {
        println!("   - ℹ️ Skipped (use subcommand `check-vision` to run specifically)");
        return 0;
    }
    if !is_ollama_online {
        println!("   - ⚠️ SKIPPED (Ollama server is offline)");
        return 0;
    }

    print!(
        "   - Testing vision model '{}' with test image... ",
        config.models.vision_model
    );
    match ollama_client
        .caption_image(
            &config.models.vision_model,
            TINY_PNG_BYTES,
            Some("Describe this image"),
        )
        .await
    {
        Ok((caption, latency)) => {
            println!("✅ SUCCESS");
            println!("     • Caption Response : {}", caption.trim());
            println!("     • Latency          : {latency:.2?}");
            0
        }
        Err(err) => {
            println!("❌ FAILED");
            println!("     Error Details: {err:#}");
            println!(
                "     👉 Ensure vision model is pulled: `ollama pull {}`",
                config.models.vision_model
            );
            i32::from(subcommand == "check-vision")
        }
    }
}

fn print_summary(missing_count: i32) {
    println!("\n========================================");
    if missing_count == 0 {
        println!("  STATUS: ALL SYSTEM CHECKS PASSED ✅");
    } else {
        println!("  STATUS: {missing_count} CHECKS FAILED ⚠️");
    }
    println!("========================================\n");
}
