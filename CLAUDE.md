# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Zeta Server is an HTTP server for AI-assisted code prediction, built with Rust using Domain-Driven Design (DDD). It provides a Zed editor-compatible API (`POST /predict_edits`) that integrates with Ollama for local LLM inference.

## Build & Development Commands

```bash
# Development
cargo run                    # Run in dev mode
cargo watch -c -x run        # Auto-reload development (requires cargo-watch)

# Testing
cargo test --lib             # Unit tests (no Ollama required)
cargo test -- --ignored      # Integration tests (requires Ollama running)
cargo test test_name         # Run specific test

# Quality checks
cargo fmt                    # Format code
cargo clippy                 # Lint
cargo build --release        # Production build
```

## Architecture (DDD Layers)

The codebase strictly follows Domain-Driven Design with four layers. Dependencies flow inward only.

### Domain Layer (`src/domain/`)
Pure business logic with NO external dependencies.
- `prediction/entities.rs`: `EditContext`, `Prediction` entities
- `prediction/value_objects.rs`: `RequestId`, `Prompt` value objects
- `prediction/services.rs`: `PromptBuilder` service
- `model/services.rs`: `ModelService` trait (LLM abstraction)

### Application Layer (`src/application/`)
Use cases orchestrating domain logic.
- `use_cases/generate_prediction.rs`: `GeneratePredictionUseCase` - main business logic
- `dto/`: Request/Response DTOs for API boundaries

### Infrastructure Layer (`src/infrastructure/`)
External integrations.
- `ollama/client.rs`: `OllamaModelService` implements `ModelService` trait
- `ollama/config.rs`: Environment-based Ollama configuration
- `observability/`: Logging and metrics utilities

### Interface Layer (`src/interface/`)
HTTP API.
- `http/handlers.rs`: Route handlers (`predict_edits`, `health_check`)
- `http/server.rs`: Actix-web server setup with middleware
- `config.rs`: Server configuration (host, port)

## Key Patterns

- **Trait abstraction**: `ModelService` trait enables mocking and swapping LLM providers
- **Dependency injection**: Services injected via constructors for testability
- **Result<T> error handling**: Uses `anyhow::Result` throughout
- **Async/await**: All I/O is async with Tokio runtime

## Layer Dependencies

Domain layer must have NO imports from other layers. When modifying:
- Domain: No external framework dependencies
- Application: Can import from domain only
- Infrastructure: Can import from domain/application
- Interface: Can import from all layers

## Configuration

All via environment variables (see `.env.example`):
- `HOST`, `PORT`: Server binding (default: 127.0.0.1:9000)
- `OLLAMA_HOST`, `OLLAMA_PORT`, `MODEL_NAME`, `CONTEXT_LENGTH`: Ollama connection (context window default: 8192)
- `RUST_LOG`: Log level filtering
