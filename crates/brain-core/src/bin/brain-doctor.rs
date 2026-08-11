use anyhow::Result;
use brain_core::{Config, OllamaClient};
use std::env;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let subcommand = args.get(1).map(|s| s.as_str()).unwrap_or("check-all");

    println!("========================================");
    println!("        FAMILY BRAIN DOCTOR REPORT      ");
    println!("========================================\n");

    // 1. Config loading check
    print!("[1/3] Loading configuration... ");
    let config = match Config::load_default() {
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
            println!("      Error: {:#}", err);
            std::process::exit(1);
        }
    };

    println!("\n[2/3] Checking required data directories...");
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
            println!("   - {:<24} [{}] : ⚠️ MISSING (creating...)", name, path.display());
            if let Err(e) = std::fs::create_dir_all(path) {
                println!("     Failed to create: {}", e);
                missing_count += 1;
            } else {
                println!("     Successfully created!");
            }
        }
    }

    if let Some(db_parent) = config.storage.db_path.parent() {
        if db_parent.exists() {
            println!("   - {:<24} [{}] : ✅ OK", "Database Parent Dir", db_parent.display());
        } else {
            println!("   - {:<24} [{}] : ⚠️ MISSING (creating...)", "Database Parent Dir", db_parent.display());
            let _ = std::fs::create_dir_all(db_parent);
        }
    }

    // 3. Ollama Connectivity Check
    println!("\n[3/3] Checking Ollama model server connectivity...");
    let ollama_client = OllamaClient::new(&config.ollama.base_url, config.ollama.timeout_seconds);

    match ollama_client.ping().await {
        Ok(version) => {
            println!("   - Ollama Ping [{}] : ✅ REACHABLE (v{})", ollama_client.base_url(), version);
            match ollama_client.list_models().await {
                Ok(models) => {
                    println!("   - Local Models Found ({}) :", models.len());
                    for model in &models {
                        println!("       • {}", model);
                    }

                    // Check configured models presence
                    let chat_found = models.iter().any(|m| m.contains(&config.models.chat_model));
                    let vision_found = models.iter().any(|m| m.contains(&config.models.vision_model));
                    let embed_found = models.iter().any(|m| m.contains(&config.models.embedding_model));

                    if !chat_found {
                        println!("     ⚠️ Chat model '{}' not found in Ollama. Pull with: `ollama pull {}`", config.models.chat_model, config.models.chat_model);
                    }
                    if !vision_found {
                        println!("     ⚠️ Vision model '{}' not found in Ollama. Pull with: `ollama pull {}`", config.models.vision_model, config.models.vision_model);
                    }
                    if !embed_found {
                        println!("     ⚠️ Embedding model '{}' not found in Ollama. Pull with: `ollama pull {}`", config.models.embedding_model, config.models.embedding_model);
                    }
                }
                Err(err) => {
                    println!("   - Ollama List Models : ⚠️ FAILED ({:#})", err);
                }
            }
        }
        Err(err) => {
            println!("   - Ollama Ping [{}] : ❌ UNREACHABLE", ollama_client.base_url());
            println!("     Error Details: {:#}", err);
            println!("     👉 Suggestion: Ensure Ollama is running (`ollama serve` or `docker compose up -d`).");
            if subcommand == "check-ollama" {
                missing_count += 1;
            }
        }
    }

    println!("\n========================================");
    if missing_count == 0 {
        println!("  STATUS: ALL SYSTEM CHECKS PASSED ✅");
    } else {
        println!("  STATUS: {} CHECKS FAILED ⚠️", missing_count);
    }
    println!("========================================\n");

    Ok(())
}
