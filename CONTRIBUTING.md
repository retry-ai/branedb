# Contributing to BraneDB

Thank you for your interest in contributing to BraneDB! This document provides guidelines and instructions for contributing.

## Getting Started

### Prerequisites

- Rust 1.70 or later
- Node.js 18 or later (for Node.js bindings)
- npm or yarn

### Building from Source

```bash
# Clone the repository
git clone https://github.com/branedb/branedb.git
cd branedb

# Build Rust crates
cargo build --release

# Build Node.js bindings (optional)
cd crates/node
npm install
npm run build
```

### Running Tests

```bash
# Run Rust tests
cargo test

# Run Node.js tests
cd crates/node
npm test
```

### Running the Server

```bash
# Development mode
cargo run -p branedb-server -- ./data/dev.db

# With authentication
BRANEDB_ADMIN_TOKEN=your-secret-token cargo run -p branedb-server -- ./data/dev.db
```

## Project Structure

```
branedb/
├── crates/
│   ├── core/      # Core database engine (Rust)
│   ├── node/      # Node.js bindings (NAPI-RS)
│   └── server/    # REST API server (Axum)
├── examples/      # Example code and data
└── scripts/       # Utility scripts
```

## Development Guidelines

### Code Style

- **Rust**: Follow standard Rust formatting (`cargo fmt`)
- **JavaScript**: Follow existing style in the codebase
- Run `cargo clippy` before submitting PRs

### Commit Messages

- Use clear, descriptive commit messages
- Start with a verb in imperative mood (e.g., "Add", "Fix", "Update")
- Reference issues when applicable (e.g., "Fix #123")

### Pull Requests

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/my-feature`)
3. Make your changes
4. Run tests (`cargo test`)
5. Submit a pull request

### PR Checklist

- [ ] Code compiles without warnings
- [ ] Tests pass
- [ ] Documentation updated if needed
- [ ] Commit messages are clear
- [ ] PR description explains the changes

## Areas for Contribution

### Good First Issues

Look for issues labeled `good first issue` for beginner-friendly tasks.

### Priority Areas

- **Documentation**: Improve API docs, add examples
- **Testing**: Add integration tests, improve coverage
- **Performance**: Optimize queries, reduce memory usage
- **Features**: New search capabilities, graph algorithms

## Reporting Issues

When reporting issues, please include:

- BraneDB version
- Operating system
- Steps to reproduce
- Expected vs actual behavior
- Error messages (if any)

## Code of Conduct

Be respectful and inclusive. We welcome contributors of all backgrounds and experience levels.

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
