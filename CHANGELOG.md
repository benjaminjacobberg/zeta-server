# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-11-23

### Added - Initial Release

#### 🏗️ Architecture
- Implemented **Domain-Driven Design (DDD)** architecture with clear layer separation
- Created four distinct layers:
  - **Domain Layer**: Pure business logic (entities, value objects, services)
  - **Application Layer**: Use cases and DTOs
  - **Infrastructure Layer**: External integrations (Ollama, logging, metrics)
  - **Interface Layer**: HTTP API (Actix-web handlers and server)

#### 📦 Domain Layer
- **Entities**:
  - `EditContext`: Represents code editing context with input events and excerpts
  - `Prediction`: Domain entity for code prediction results
- **Value Objects**:
  - `RequestId`: Unique identifier for each prediction request (UUID-based)
  - `Prompt`: Immutable prompt content for LLM
- **Services**:
  - `PromptBuilder`: Domain service for building prompts from edit context
  - `ModelService`: Trait defining contract for LLM providers
- **Tests**: 26 unit tests covering domain logic

#### 🎯 Application Layer
- **Use Cases**:
  - `GeneratePredictionUseCase`: Main business logic for generating code predictions
- **DTOs**:
  - `PredictEditsRequestDto`: Request payload from Zed editor
  - `PredictEditsResponseDto`: Response payload to Zed editor
- **Tests**: 28 unit tests covering use cases and DTOs

#### 🔧 Infrastructure Layer
- **Ollama Integration**:
  - `OllamaModelService`: Implementation of `ModelService` trait using ollama-rs
  - `OllamaConfig`: Environment-based configuration for Ollama connection
  - Support for multiple models and remote Ollama instances
- **Observability**:
  - `Timer`: RAII-based execution time measurement with automatic logging
  - `init_logging`: Structured logging setup with tracing-subscriber
- **Tests**: 29 unit tests + 3 integration tests (require running Ollama)

#### 🌐 Interface Layer
- **HTTP Server**:
  - Built with Actix-web for high performance
  - 4 worker threads for concurrent request handling
  - Middleware: Logging, compression
- **Endpoints**:
  - `POST /predict_edits`: Generate code predictions (main endpoint)
  - `GET /health`: Health check endpoint
- **Configuration**:
  - `AppConfig`: Environment-based server configuration
  - Support for custom host and port binding
- **Tests**: 25 unit tests covering HTTP handlers and routing

---

**Full Changelog**: https://github.com/yourorg/zeta-server/commits/v0.1.0
