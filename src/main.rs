mod email;
mod pdf;
mod llm;
mod db;
mod config;

use anyhow::Result;
use clap::Parser;
use tracing::info;

#[derive(Parser, Debug)]
#[command(name = "email-scraper")]
#[command(about = "Scrape bank statements from email PDFs", long_about = None)]
struct Args {
    #[arg(short, long, default_value = "false")]
    dry_run: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();
    
    // Load configuration
    dotenv::dotenv().ok();
    let config = config::Config::from_env()?;
    
    // Parse CLI arguments
    let args = Args::parse();
    
    info!("Starting email scraper...");
    
    // Initialize database
    let db = db::Database::new(&config.database_url).await?;
    db.migrate().await?;
    
    // Connect to IMAP
    info!("Connecting to IMAP server...");
    let mut imap_client = email::ImapClient::new(&config.imap_config).await?;
    
    // Fetch unread emails
    info!("Fetching unread emails...");
    let emails = imap_client.fetch_unread_emails().await?;
    info!("Found {} unread emails", emails.len());
    
    // Process each email
    for email_data in emails {
        info!("Processing email: {}", email_data.subject);
        
        // Extract PDFs from email
        let pdfs = email::extract_pdfs(&email_data)?;
        info!("Found {} PDF attachments", pdfs.len());
        
        for (filename, pdf_bytes) in pdfs {
            info!("Processing PDF: {}", filename);
            
            // Extract text from PDF
            let text = pdf::extract_text(&pdf_bytes)?;
            info!("Extracted {} characters of text", text.len());
            
            if args.dry_run {
                info!("Dry run mode - skipping LLM and database operations");
                println!("PDF: {}\nText preview: {}...", filename, &text[..text.len().min(200)]);
                continue;
            }
            
            // Send to LLM for parsing
            info!("Sending to LLM for analysis...");
            let parsed_data = llm::parse_bank_statement(&text, &config.llm_config).await?;
            info!("Parsed bank statement data: {:?}", parsed_data);
            
            // Store in database
            info!("Storing data in database...");
            db.store_transaction(&parsed_data).await?;
            
            info!("Successfully processed {}", filename);
        }
    }
    
    info!("Email scraping completed successfully");
    Ok(())
}
