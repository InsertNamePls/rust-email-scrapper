# Testing Guide

## Testing Without Real Bank Statements

If you want to test the application without waiting for real bank statements, here are some approaches:

### 1. Send Yourself a Test Email

Create a dummy bank statement and send it to yourself:

#### Option A: Use a Text-based PDF
Create a simple text file and convert it to PDF:

```txt
ABC Bank Statement
Account Number: 1234567890
Statement Period: January 2024

Date        Description                 Amount      Type
2024-01-05  Salary Deposit             $5,000.00   Credit
2024-01-10  Grocery Store              $150.25     Debit
2024-01-15  Online Purchase            $89.99      Debit
2024-01-20  Electric Bill              $125.50     Debit
2024-01-25  ATM Withdrawal             $200.00     Debit

Closing Balance: $4,434.26
```

Convert to PDF using:
```bash
# On Linux with pandoc
pandoc test-statement.txt -o test-statement.pdf

# On macOS
textutil -convert pdf test-statement.txt

# Online tools
# Use any online text-to-PDF converter
```

Then email it to yourself with "Bank Statement" in the subject.

#### Option B: Create a More Realistic Statement

Use a spreadsheet (Google Sheets, Excel) to create a realistic-looking statement:

```
| ABC Bank | Statement |
|----------|-----------|
| Account: 1234567890 |
| Period: Jan 1-31, 2024 |

| Date       | Description          | Debit    | Credit   | Balance  |
|------------|---------------------|----------|----------|----------|
| 2024-01-01 | Opening Balance     |          |          | 1,000.00 |
| 2024-01-05 | Payroll Deposit     |          | 3,500.00 | 4,500.00 |
| 2024-01-08 | Rent Payment        | 1,200.00 |          | 3,300.00 |
| 2024-01-10 | Grocery Store       | 125.50   |          | 3,174.50 |
| 2024-01-12 | Gas Station         | 45.00    |          | 3,129.50 |
| 2024-01-15 | Restaurant          | 65.25    |          | 3,064.25 |
```

Export as PDF and email to yourself.

### 2. Mock LLM Response (Development)

For testing without an LLM, you can modify `src/llm.rs` temporarily:

```rust
pub async fn parse_bank_statement(text: &str, config: &LlmConfig) -> Result<BankStatementData> {
    // Mock response for testing
    Ok(BankStatementData {
        account_number: Some("1234567890".to_string()),
        bank_name: Some("Test Bank".to_string()),
        statement_date: Some("2024-01-31".to_string()),
        transactions: vec![
            Transaction {
                date: "2024-01-05".to_string(),
                description: "Salary Deposit".to_string(),
                amount: 3500.00,
                transaction_type: "credit".to_string(),
            },
            Transaction {
                date: "2024-01-10".to_string(),
                description: "Grocery Store".to_string(),
                amount: 125.50,
                transaction_type: "debit".to_string(),
            },
        ],
    })
}
```

### 3. Use Sample PDFs

Download sample bank statements:
- https://www.adobe.com/support/products/enterprise/knowledgecenter/media/c4611_sample_explain.pdf
- Or search for "sample bank statement PDF" online (use only for testing)

**Note:** Never use real bank statements from public sources!

### 4. Integration Testing

Create an integration test in `tests/integration_test.rs`:

```rust
use email_scraper::{pdf, llm};

#[tokio::test]
async fn test_full_pipeline() {
    // Create a simple PDF with known content
    let test_pdf = create_test_pdf();
    
    // Extract text
    let text = pdf::extract_text(&test_pdf).unwrap();
    assert!(text.contains("Bank Statement"));
    
    // Mock LLM config
    let config = llm::LlmConfig {
        endpoint: "http://localhost:11434/api/generate".to_string(),
        model: "llama2".to_string(),
        api_key: None,
    };
    
    // This would normally call the LLM
    // let result = llm::parse_bank_statement(&text, &config).await;
}

fn create_test_pdf() -> Vec<u8> {
    // Return minimal PDF bytes
    vec![]
}
```

## Manual Testing Steps

### Step 1: Prepare Test Email
```bash
# 1. Create test PDF
echo "Test Bank Statement
Account: 1234567890
Date: 2024-01-15
Transaction: Deposit $1000.00" > test.txt

# Convert to PDF (requires wkhtmltopdf or similar)
wkhtmltopdf test.txt test-statement.pdf

# Or use online converter
```

### Step 2: Send Email
1. Compose new email in your Gmail
2. Subject: "January Bank Statement"
3. Attach: test-statement.pdf
4. Send to yourself
5. Mark as unread (important!)

### Step 3: Run Scraper in Dry-Run Mode
```bash
# First test with dry-run to see what it finds
cargo run -- --dry-run
```

Expected output:
```
INFO  email_scraper] Starting email scraper...
INFO  email_scraper] Connecting to IMAP server...
INFO  email_scraper] Fetching unread emails...
INFO  email_scraper] Found 1 unread emails
INFO  email_scraper] Processing email: January Bank Statement
INFO  email_scraper] Found 1 PDF attachments
INFO  email_scraper] Processing PDF: test-statement.pdf
INFO  email_scraper] Extracted 45 characters of text
INFO  email_scraper] Dry run mode - skipping LLM and database operations
PDF: test-statement.pdf
Text preview: Test Bank Statement
Account: 1234567890...
```

### Step 4: Run Full Pipeline
```bash
# Make sure Ollama is running with llama2 model
ollama serve &
ollama pull llama2

# Run the scraper
cargo run --release
```

Expected output:
```
INFO  email_scraper] Starting email scraper...
INFO  email_scraper] Sending to LLM for analysis...
INFO  email_scraper] Parsed bank statement data: ...
INFO  email_scraper] Storing data in database...
INFO  email_scraper] Successfully processed test-statement.pdf
```

### Step 5: Verify Database
```bash
# Check what was stored
sqlite3 data.db "SELECT * FROM statements;"
sqlite3 data.db "SELECT * FROM transactions;"
```

## Troubleshooting Tests

### No Emails Found
- Check email is marked as unread in Gmail
- Verify IMAP credentials in `.env`
- Test IMAP connection: `openssl s_client -connect imap.gmail.com:993`

### PDF Not Extracted
- Ensure PDF has text content (not just scanned image)
- Check file attachment type in email
- Try a simpler PDF with plain text

### LLM Returns Empty/Invalid JSON
- Use a more detailed prompt (edit `src/llm.rs`)
- Try different models: `llama2`, `llama3`, `mistral`
- Increase PDF text quality/detail
- Check LLM is responding: `curl -X POST http://localhost:11434/api/generate -d '{"model":"llama2","prompt":"test"}'`

### Database Errors
- Check file permissions on `data.db`
- Delete `data.db` to start fresh
- Check SQLite is installed: `sqlite3 --version`

## Performance Testing

### Test with Multiple Emails
1. Send 5-10 test emails to yourself
2. Mark all as unread
3. Run scraper
4. Measure processing time

### Load Testing LLM
```bash
# Test Ollama performance
time ollama run llama2 "Extract transaction data from: ..."
```

### Database Query Performance
```sql
-- Test query speed
.timer on
SELECT COUNT(*) FROM transactions;
SELECT * FROM transactions WHERE amount > 100;
```

## CI/CD Testing

Create `.github/workflows/test.yml`:

```yaml
name: Test

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      - run: cargo test --all-features
      - run: cargo clippy -- -D warnings
      - run: cargo fmt -- --check
```

This allows automated testing on every commit.
