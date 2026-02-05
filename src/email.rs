use anyhow::{Context, Result};
use async_imap::Session;
use async_native_tls::{TlsConnector, TlsStream};
use mailparse::{parse_mail, MailHeaderMap};
use async_std::net::TcpStream;
use futures::StreamExt;
use tracing::{info, warn};

use crate::config::ImapConfig;

pub struct ImapClient {
    session: Session<TlsStream<TcpStream>>,
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct EmailData {
    pub subject: String,
    pub from: String,
    pub raw_content: Vec<u8>,
}

impl ImapClient {
    pub async fn new(config: &ImapConfig) -> Result<Self> {
        let tcp_stream = TcpStream::connect((&config.server[..], config.port))
            .await
            .context("Failed to connect to IMAP server")?;

        let tls = TlsConnector::new();
        let tls_stream = tls
            .connect(&config.server, tcp_stream)
            .await
            .context("Failed to establish TLS connection")?;

        let client = async_imap::Client::new(tls_stream);
        let mut session = client
            .login(&config.username, &config.password)
            .await
            .map_err(|e| anyhow::anyhow!("IMAP login failed: {:?}", e))?;

        // Select INBOX
        session
            .select("INBOX")
            .await
            .context("Failed to select INBOX")?;

        Ok(ImapClient { session })
    }

    pub async fn fetch_unread_emails(&mut self) -> Result<Vec<EmailData>> {
        let mut emails = Vec::new();

        // Search for unread emails
        let search_result = self
            .session
            .search("UNSEEN")
            .await
            .context("Failed to search for unread emails")?;

        info!("Found {} unread message IDs", search_result.len());

        for msg_id in search_result.iter() {
            match self.fetch_email(*msg_id).await {
                Ok(email) => emails.push(email),
                Err(e) => warn!("Failed to fetch email {}: {}", msg_id, e),
            }
        }

        Ok(emails)
    }

    async fn fetch_email(&mut self, msg_id: u32) -> Result<EmailData> {
        let mut messages = self
            .session
            .fetch(msg_id.to_string(), "RFC822")
            .await
            .context("Failed to fetch email")?;

        let message = messages
            .next()
            .await
            .context("No message found")??;

        let body = message
            .body()
            .context("Message has no body")?;

        let parsed = parse_mail(body)
            .context("Failed to parse email")?;

        let subject = parsed
            .headers
            .get_first_value("Subject")
            .unwrap_or_else(|| "(No Subject)".to_string());

        let from = parsed
            .headers
            .get_first_value("From")
            .unwrap_or_else(|| "(Unknown)".to_string());

        Ok(EmailData {
            subject,
            from,
            raw_content: body.to_vec(),
        })
    }
}

pub fn extract_pdfs(email_data: &EmailData) -> Result<Vec<(String, Vec<u8>)>> {
    let parsed = parse_mail(&email_data.raw_content)
        .context("Failed to parse email for PDFs")?;

    let mut pdfs = Vec::new();

    fn extract_from_part(part: &mailparse::ParsedMail, pdfs: &mut Vec<(String, Vec<u8>)>) {
        // Check if this part is a PDF attachment
        let ctype = part.ctype.mimetype.to_lowercase();
        if ctype.contains("pdf") || ctype == "application/pdf" {
            if let Some(filename) = part.get_content_disposition().params.get("filename") {
                if filename.to_lowercase().ends_with(".pdf") {
                    if let Ok(body) = part.get_body_raw() {
                        pdfs.push((filename.clone(), body));
                    }
                }
            }
        }

        // Recursively check subparts
        for subpart in &part.subparts {
            extract_from_part(subpart, pdfs);
        }
    }

    extract_from_part(&parsed, &mut pdfs);

    Ok(pdfs)
}
