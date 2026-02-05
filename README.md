# Rust Email Scraper

A Rust CLI application that scrapes bank statements from email PDFs, extracts transaction data using LLM, and stores it in a database for financial tracking.

## Features

- 🔐 **IMAP Email Connectivity**: Connects to Gmail (or any IMAP server) to fetch unread emails
- 📧 **PDF Extraction**: Automatically extracts PDF attachments from emails
- 📄 **Text Extraction**: Converts PDF bytes to raw text using `pdf-extract`
- 🤖 **LLM Integration**: Sends text to local or remote LLM for intelligent parsing
- 💾 **Database Storage**: Stores parsed transactions in SQLite or PostgreSQL using SQLx
- 🐳 **Docker Support**: Fully containerized with Docker and Docker Compose
- ⚡ **Async Runtime**: Built on Tokio for high-performance async operations
- 🛡️ **Error Handling**: Robust error handling with anyhow

## Prerequisites

- Rust 1.70+ (for local development)
- Docker and Docker Compose (for containerized deployment)
- Gmail account with App Password (for IMAP access)
- Local LLM (Ollama recommended) or OpenAI API key

## Getting Started

### 1. Clone the Repository

```bash
git clone https://github.com/InsertNamePls/rust-email-scrapper.git
cd rust-email-scrapper
```

### 2. Configuration

Copy the example environment file and configure it:

```bash
cp .env.example .env
```

Edit `.env` with your credentials:

```env
# IMAP Configuration (Gmail example)
IMAP_SERVER=imap.gmail.com
IMAP_PORT=993
IMAP_USERNAME=your-email@gmail.com
IMAP_PASSWORD=your-app-password

# LLM Configuration
LLM_ENDPOINT=http://localhost:11434/api/generate  # Ollama
LLM_MODEL=llama2
# LLM_API_KEY=sk-...  # Only needed for OpenAI

# Database
DATABASE_URL=sqlite://data.db
```

### 3. Gmail App Password Setup

1. Enable 2-Factor Authentication on your Google account
2. Go to [Google App Passwords](https://myaccount.google.com/apppasswords)
3. Generate a new app password for "Mail"
4. Use this password in your `.env` file

### 4. Run with Docker Compose

```bash
docker-compose up -d
```

This will start:
- The email scraper service
- Ollama (local LLM) on port 11434

### 5. Pull LLM Model (First Time)

```bash
docker exec -it ollama ollama pull llama2
```

## Local Development

### Build

```bash
cargo build --release
```

### Run

```bash
cargo run
```

### Dry Run Mode

Test without sending to LLM or database:

```bash
cargo run -- --dry-run
```

## Architecture

```
┌─────────────┐
│    Gmail    │
│    IMAP     │
└──────┬──────┘
       │
       │ Fetch unread emails
       ▼
┌─────────────┐
│   Email     │
│  Processor  │──► Extract PDFs
└──────┬──────┘
       │
       │ PDF bytes
       ▼
┌─────────────┐
│    PDF      │
│  Extractor  │──► Convert to text
└──────┬──────┘
       │
       │ Raw text
       ▼
┌─────────────┐
│     LLM     │
│   Parser    │──► Parse transactions
└──────┬──────┘
       │
       │ Structured data
       ▼
┌─────────────┐
│  Database   │
│   (SQLx)    │──► Store transactions
└─────────────┘
```

## Database Schema

### Statements Table

```sql
CREATE TABLE statements (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    account_number TEXT,
    bank_name TEXT,
    statement_date TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);
```

### Transactions Table

```sql
CREATE TABLE transactions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    statement_id INTEGER,
    date TEXT NOT NULL,
    description TEXT NOT NULL,
    amount REAL NOT NULL,
    transaction_type TEXT NOT NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (statement_id) REFERENCES statements(id)
);
```

## LLM Configuration

### Local LLM (Ollama)

```env
LLM_ENDPOINT=http://localhost:11434/api/generate
LLM_MODEL=llama2
```

### Remote LLM (OpenAI)

```env
LLM_ENDPOINT=https://api.openai.com/v1/chat/completions
LLM_MODEL=gpt-3.5-turbo
LLM_API_KEY=sk-your-api-key
```

## Deployment on Proxmox LXC

### 1. Create LXC Container

```bash
pct create 100 local:vztmpl/debian-12-standard_12.0-1_amd64.tar.zst \
  --hostname email-scraper \
  --memory 2048 \
  --cores 2 \
  --net0 name=eth0,bridge=vmbr0,ip=dhcp
```

### 2. Install Docker in LXC

```bash
pct enter 100
curl -fsSL https://get.docker.com | sh
```

### 3. Deploy Application

```bash
git clone https://github.com/InsertNamePls/rust-email-scrapper.git
cd rust-email-scrapper
cp .env.example .env
# Edit .env with your configuration
docker-compose up -d
```

## Testing

Run tests:

```bash
cargo test
```

## Logging

The application uses `tracing` for structured logging. Configure log level:

```bash
RUST_LOG=debug cargo run
```

Log levels: `error`, `warn`, `info`, `debug`, `trace`

## Troubleshooting

### IMAP Connection Issues

- Ensure Gmail "Less secure app access" is disabled (use App Passwords)
- Check firewall allows outbound connections on port 993

### PDF Extraction Fails

- Ensure PDFs are not password-protected
- Some scanned PDFs may not extract text properly

### LLM Not Responding

- Verify Ollama is running: `docker ps`
- Check logs: `docker logs ollama`
- Test endpoint: `curl http://localhost:11434/api/generate`

## Contributing

Contributions are welcome! Please open an issue or submit a pull request.

## License

MIT License - see LICENSE file for details

## Dependencies

- `tokio` - Async runtime
- `async-imap` - IMAP client
- `mailparse` - Email parsing
- `pdf-extract` - PDF text extraction
- `reqwest` - HTTP client for LLM
- `sqlx` - SQL database toolkit
- `anyhow` - Error handling
- `clap` - CLI argument parsing
- `serde` - Serialization
- `tracing` - Logging

## Roadmap

- [ ] Web UI for viewing transactions
- [ ] Support for multiple email accounts
- [ ] Scheduled execution (cron)
- [ ] Transaction categorization
- [ ] Budget tracking
- [ ] Export to CSV/JSON
- [ ] Email notification on completion

## Security Notes

- Never commit `.env` file with credentials
- Use app passwords, not main account passwords
- Rotate credentials regularly
- Run container as non-root user (configured in Dockerfile)

## Support

For issues and questions, please open an issue on GitHub.