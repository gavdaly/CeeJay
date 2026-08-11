# Local AI Models Setup Guide

Family Brain relies on locally hosted machine learning models running via **Ollama**. No external API keys or cloud connections are required.

---

## 1. Install & Start Ollama

### macOS / Linux / Windows
Download and install Ollama from [ollama.com](https://ollama.com/download), or install via Homebrew on macOS:

```bash
brew install ollama
ollama serve
```

---

## 2. Pull Required Models

Open a terminal and run the following commands to pull the necessary models for chat, vision, and embeddings:

### Primary Models (Default Config)

```bash
# 1. Primary Chat Model (Gemma 4)
ollama pull gemma4

# 2. Vision Model (Moondream for image captioning)
ollama pull moondream

# 3. Embedding Model (Nomic Embed Text)
ollama pull nomic-embed-text
```

---

## 3. Alternative / Fallback Models

If `gemma4` or `moondream` are unavailable or resource-constrained on your system, you can use these fallbacks:

### Alternative Chat Models
```bash
# Fallback Chat Model 1: Gemma 3
ollama pull gemma3

# Fallback Chat Model 2: LLaMA 3.1 (8B)
ollama pull llama3.1

# Fallback Chat Model 3: Qwen 2.5 (7B)
ollama pull qwen2.5
```

### Alternative Vision Models
```bash
# Fallback Vision Model: LLaVA (7B or 13B)
ollama pull llava
```

---

## 4. Verification

After pulling models, list all locally available models with:

```bash
ollama list
```

Then run the Family Brain doctor diagnostic to verify connectivity:

```bash
cargo run --bin brain-doctor -- check-ollama
```

---

## 5. Configuration Updates

If you change the model names, update `config/default.toml` or set environment variables accordingly:

```toml
[models]
chat_model = "gemma4"
fallback_chat_model = "gemma3"
vision_model = "moondream"
fallback_vision_model = "llava"
embedding_model = "nomic-embed-text"
```
