# Usage Examples

## Quick Start Guide

### 1. Local Development Setup

```bash
# Clone the repository
git clone https://github.com/InsertNamePls/rust-email-scrapper.git
cd rust-email-scrapper

# Create .env file from example
cp .env.example .env

# Edit .env with your credentials
nano .env
```

### 2. Configure Gmail for IMAP

#### Enable IMAP in Gmail:
1. Go to Gmail Settings → See all settings → Forwarding and POP/IMAP
2. Enable IMAP
3. Save changes

#### Create App Password:
1. Visit https://myaccount.google.com/apppasswords
2. Select "Mail" and your device
3. Copy the generated password
4. Use this in your `.env` file

Example `.env`:
```env
IMAP_SERVER=imap.gmail.com
IMAP_PORT=993
IMAP_USERNAME=your-email@gmail.com
IMAP_PASSWORD=abcd efgh ijkl mnop  # App password from Google
LLM_ENDPOINT=http://localhost:11434/api/generate
LLM_MODEL=llama2
DATABASE_URL=sqlite://data.db
```

### 3. Setup Local LLM with Ollama

#### Install Ollama:
```bash
# Linux
curl -fsSL https://ollama.ai/install.sh | sh

# macOS
brew install ollama

# Windows
# Download from https://ollama.ai/download
```

#### Pull a Model:
```bash
# Start Ollama service
ollama serve &

# Pull llama2 model (recommended)
ollama pull llama2

# Or try other models:
ollama pull llama3
ollama pull mistral
```

### 4. Run the Application

#### Option A: Using Docker Compose (Recommended)
```bash
# Start all services (app + Ollama)
docker-compose up -d

# View logs
docker-compose logs -f email-scraper

# Stop services
docker-compose down
```

#### Option B: Using Cargo (Local Development)
```bash
# Build
cargo build --release

# Run
./target/release/email-scraper

# Or with cargo run
cargo run --release
```

#### Option C: Dry Run Mode (Testing)
```bash
# Test without sending to LLM or database
cargo run -- --dry-run
```

### 5. Verify Setup

#### Check IMAP Connection:
```bash
# Use openssl to test IMAP
openssl s_client -connect imap.gmail.com:993
```

#### Check Ollama:
```bash
# Test Ollama API
curl http://localhost:11434/api/generate -d '{
  "model": "llama2",
  "prompt": "Hello!",
  "stream": false
}'
```

#### Check Database:
```bash
# SQLite
sqlite3 data.db "SELECT * FROM statements;"
sqlite3 data.db "SELECT * FROM transactions;"
```

## Advanced Usage

### Using PostgreSQL Instead of SQLite

```env
# In .env
DATABASE_URL=postgres://username:password@localhost/dbname
```

```bash
# Create database
createdb email_scraper

# Run migrations (automatic on first run)
cargo run
```

### Using OpenAI Instead of Local LLM

```env
# In .env
LLM_ENDPOINT=https://api.openai.com/v1/chat/completions
LLM_MODEL=gpt-3.5-turbo
LLM_API_KEY=sk-your-api-key-here
```

### Scheduled Execution with Cron

```bash
# Edit crontab
crontab -e

# Run every day at 9 AM
0 9 * * * cd /path/to/rust-email-scrapper && /usr/local/bin/docker-compose up

# Or with systemd timer (recommended for Docker on Proxmox)
```

### Running on Proxmox LXC Container

```bash
# 1. Create LXC container (Ubuntu 22.04 or Debian 12)
pct create 100 local:vztmpl/ubuntu-22.04-standard_22.04-1_amd64.tar.zst \
  --hostname email-scraper \
  --memory 4096 \
  --cores 4 \
  --net0 name=eth0,bridge=vmbr0,ip=dhcp \
  --storage local-lvm

# 2. Start container
pct start 100

# 3. Enter container
pct enter 100

# 4. Install Docker
curl -fsSL https://get.docker.com | sh

# 5. Clone and setup
git clone https://github.com/InsertNamePls/rust-email-scrapper.git
cd rust-email-scrapper
cp .env.example .env
nano .env  # Edit configuration

# 6. Run
docker-compose up -d

# 7. Check logs
docker-compose logs -f
```

### Systemd Service (Auto-start on boot)

Create `/etc/systemd/system/email-scraper.service`:

```ini
[Unit]
Description=Email Scraper Service
Requires=docker.service
After=docker.service

[Service]
Type=oneshot
WorkingDirectory=/opt/email-scraper
ExecStart=/usr/bin/docker-compose up
ExecStop=/usr/bin/docker-compose down
RemainAfterExit=yes

[Install]
WantedBy=multi-user.target
```

Enable and start:
```bash
sudo systemctl daemon-reload
sudo systemctl enable email-scraper
sudo systemctl start email-scraper
```

## Troubleshooting

### IMAP Authentication Failed
- Verify App Password is correct (no spaces)
- Ensure IMAP is enabled in Gmail
- Check 2FA is enabled on Google account

### LLM Not Responding
```bash
# Check if Ollama is running
docker ps | grep ollama

# Restart Ollama
docker-compose restart ollama

# View Ollama logs
docker-compose logs ollama
```

### PDF Extraction Fails
- Check PDF is not encrypted/password-protected
- Some scanned PDFs may not contain extractable text
- Try using OCR preprocessing for scanned documents

### Database Locked Error
- Ensure only one instance is running
- Check file permissions on `data.db`
- Consider using PostgreSQL for concurrent access

### Docker Build Fails
```bash
# Clear Docker cache and rebuild
docker-compose down
docker-compose build --no-cache
docker-compose up -d
```

## Monitoring

### View Application Logs
```bash
# Docker Compose
docker-compose logs -f email-scraper

# Increase log verbosity
# In .env: RUST_LOG=debug
docker-compose restart email-scraper
```

### Query Database
```bash
# Enter container
docker exec -it email-scraper sh

# Query SQLite
sqlite3 /app/data/data.db "SELECT COUNT(*) FROM transactions;"
sqlite3 /app/data/data.db "SELECT * FROM statements ORDER BY created_at DESC LIMIT 5;"
```

### Resource Usage
```bash
# Docker stats
docker stats email-scraper ollama

# Container logs size
docker-compose logs email-scraper | wc -l
```

## Security Best Practices

1. **Never commit `.env` file**
2. **Rotate credentials regularly**
3. **Use read-only IMAP credentials if possible**
4. **Keep Docker images updated**
5. **Use firewall to restrict network access**
6. **Backup database regularly**

```bash
# Backup database
cp data.db data-backup-$(date +%Y%m%d).db

# Or with Docker
docker exec email-scraper cp /app/data/data.db /app/data/backup.db
docker cp email-scraper:/app/data/backup.db ./backup.db
```

## Performance Tuning

### Optimize for Large Volumes
```rust
// Adjust in src/main.rs if needed:
// - Batch processing
// - Connection pooling
// - Concurrent PDF processing
```

### Resource Limits (docker-compose.yml)
```yaml
services:
  email-scraper:
    deploy:
      resources:
        limits:
          cpus: '2'
          memory: 2G
        reservations:
          cpus: '1'
          memory: 1G
```

## Next Steps

1. Add web UI for viewing transactions
2. Implement transaction categorization
3. Add budget tracking features
4. Export data to CSV/JSON
5. Email notifications on completion
6. Multi-account support
